use std::{
    future::Future,
    sync::{Arc, LazyLock},
    time::Duration,
};

use redis::aio::{ConnectionManager, ConnectionManagerConfig};
use serde::Serialize;
use serde_json::Value;

const UNAVAILABLE: &str = "shared state unavailable";
static CACHE_CLAIM: LazyLock<redis::Script> = LazyLock::new(|| {
    redis::Script::new(
        r#"
local cached = redis.call('GET', KEYS[1])
if cached then return {1, cached} end
if redis.call('EXISTS', KEYS[2]) == 1 then return {0, ''} end
local token = redis.call('INCR', KEYS[3])
redis.call('SET', KEYS[2], tostring(token), 'PX', 30000)
return {2, tostring(token)}
"#,
    )
});
static CACHE_PUBLISH: LazyLock<redis::Script> = LazyLock::new(|| {
    redis::Script::new(
        r#"
if redis.call('GET', KEYS[2]) ~= ARGV[1] then return 0 end
redis.call('SET', KEYS[1], ARGV[2], 'PX', ARGV[3])
redis.call('DEL', KEYS[2])
return 1
"#,
    )
});
static INGRESS_ADMIT: LazyLock<redis::Script> = LazyLock::new(|| {
    redis::Script::new(
        r#"
local clock = redis.call('TIME')
local now = tonumber(clock[1]) * 1000 + math.floor(tonumber(clock[2]) / 1000)
local previous = tonumber(redis.call('HGET', KEYS[1], 'at')) or now
local tokens = tonumber(redis.call('HGET', KEYS[1], 'tokens')) or 20
-- One bucket for the entire API, shared by all API and ingress replicas.
tokens = math.min(20, tokens + math.max(0, now - previous) * 0.005)
local retry = 0
if tokens >= 1 then tokens = tokens - 1 else retry = math.ceil((1 - tokens) / 0.005) end
redis.call('HSET', KEYS[1], 'at', math.max(now, previous), 'tokens', tokens)
redis.call('PEXPIRE', KEYS[1], 60000)
return retry
"#,
    )
});

/// A multiplexed connection to the namespace's persistent coordinator. Once configured, callers
/// never fall back to per-process state: outage must not multiply budgets or accept replays.
#[derive(Clone)]
pub struct SharedStore {
    pub connection: ConnectionManager,
    namespace: Arc<str>,
}

impl SharedStore {
    pub async fn connect(url: &str, namespace: &str) -> Result<Self, String> {
        if namespace.is_empty()
            || namespace.len() > 64
            || !namespace
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        {
            return Err(
                "REDIS_NAMESPACE must be 1-64 letters, digits, hyphens, or underscores".into(),
            );
        }
        // Error text deliberately excludes the connection URL, which contains the password.
        let client = redis::Client::open(url).map_err(|_| "invalid REDIS_URL".to_owned())?;
        let config = ConnectionManagerConfig::new()
            .set_connection_timeout(Some(Duration::from_secs(2)))
            .set_response_timeout(Some(Duration::from_secs(2)))
            .set_number_of_retries(1);
        let connection = tokio::time::timeout(
            Duration::from_secs(5),
            ConnectionManager::new_with_config(client, config),
        )
        .await
        .map_err(|_| UNAVAILABLE.to_owned())?
        .map_err(|_| UNAVAILABLE.to_owned())?;
        Ok(Self {
            connection,
            namespace: Arc::from(namespace),
        })
    }

    pub fn key(&self, suffix: &str) -> String {
        format!("{}:{suffix}", self.namespace)
    }

    pub async fn ping(&self) -> Result<(), String> {
        tokio::time::timeout(
            Duration::from_secs(2),
            redis::cmd("PING").query_async::<String>(&mut self.connection.clone()),
        )
        .await
        .map_err(|_| UNAVAILABLE.to_owned())?
        .map(|_| ())
        .map_err(|_| UNAVAILABLE.to_owned())
    }

    /// Returns a retry delay in milliseconds (zero means admitted). This is used by Traefik's
    /// internal ForwardAuth endpoint, not a user-selected key or forwarded IP address.
    pub async fn admit(&self) -> Result<u64, String> {
        tokio::time::timeout(
            Duration::from_secs(2),
            INGRESS_ADMIT
                .key(self.key("ingress:api"))
                .invoke_async(&mut self.connection.clone()),
        )
        .await
        .map_err(|_| UNAVAILABLE.to_owned())?
        .map_err(|_| UNAVAILABLE.to_owned())
    }

    pub async fn cached<F, Fut, T>(
        &self,
        key: &str,
        ttl: Duration,
        error_ttl: Duration,
        fetch: F,
    ) -> Result<Arc<Value>, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, String>>,
        T: Serialize,
    {
        let data_key = self.key(&format!("cache:{key}"));
        let lock_key = self.key(&format!("cache-lock:{key}"));
        let sequence_key = self.key("cache-sequence");
        let mut connection = self.connection.clone();
        let mut fetch = Some(fetch);
        tokio::time::timeout(Duration::from_secs(25), async {
            loop {
                let (state, value): (i64, String) = CACHE_CLAIM
                    .key(&data_key)
                    .key(&lock_key)
                    .key(&sequence_key)
                    .invoke_async(&mut connection)
                    .await
                    .map_err(|_| UNAVAILABLE.to_owned())?;
                match state {
                    1 => {
                        return serde_json::from_str::<Result<Arc<Value>, String>>(&value)
                            .map_err(|_| "invalid shared cache entry".to_owned())?;
                    }
                    2 => {
                        let fetch = fetch
                            .take()
                            .ok_or_else(|| "cache fetch already consumed".to_owned())?;
                        // The fetch deadline is shorter than the lease, and publication is fenced.
                        // A cancelled/crashed owner cannot overwrite the next owner's result.
                        let result =
                            match tokio::time::timeout(Duration::from_secs(20), fetch()).await {
                                Ok(result) => result.and_then(|data| {
                                    serde_json::to_value(data)
                                        .map(Arc::new)
                                        .map_err(|_| "serialization failed".to_owned())
                                }),
                                Err(_) => Err("provider request timed out".to_owned()),
                            };
                        let lifetime = if result.is_ok() { ttl } else { error_ttl };
                        let payload = serde_json::to_vec(&result)
                            .map_err(|_| "serialization failed".to_owned())?;
                        let published: i64 = CACHE_PUBLISH
                            .key(&data_key)
                            .key(&lock_key)
                            .arg(value)
                            .arg(payload)
                            .arg(lifetime.as_millis().clamp(1, u64::MAX as u128) as u64)
                            .invoke_async(&mut connection)
                            .await
                            .map_err(|_| UNAVAILABLE.to_owned())?;
                        if published != 1 {
                            return Err("shared cache lease expired".into());
                        }
                        return result;
                    }
                    _ => tokio::time::sleep(Duration::from_millis(50)).await,
                }
            }
        })
        .await
        .map_err(|_| "shared cache wait timed out".to_owned())?
    }
}

#[cfg(test)]
mod tests;
