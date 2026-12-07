use std::{
    sync::{Arc, LazyLock},
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    Json,
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use hmac::{Hmac, Mac};
use redis::Script;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::Sha256;
use tokio::sync::Mutex;

use crate::store::SharedStore;

type HmacSha256 = Hmac<Sha256>;

pub const MAX_REPORT_BYTES: usize = 4096;

#[derive(Clone, Serialize, Deserialize)]
pub struct ZedActivity {
    pub workspace: String,
    pub file: String,
    pub active_seconds: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_active_at: Option<u64>,
    #[serde(default)]
    pub is_active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
}

impl ZedActivity {
    fn valid(&self) -> bool {
        [&self.workspace, &self.file].into_iter().all(|name| {
            !name.is_empty()
                && name.len() <= 128
                && name != "."
                && name != ".."
                && !name
                    .chars()
                    .any(|ch| ch.is_control() || ch == '/' || ch == '\\')
        }) && self.repo.as_ref().is_none_or(|r| {
            !r.is_empty()
                && r.len() <= 128
                && r.chars().all(|ch| {
                    ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' || ch == '/'
                })
                && r.split('/').count() == 2
        })
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Report {
    pub cpu_percent: f64,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub disk_used_bytes: u64,
    pub disk_total_bytes: u64,
    pub uptime_seconds: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zed: Option<ZedActivity>,
}

impl Report {
    fn valid(&self) -> bool {
        self.cpu_percent.is_finite()
            && (0.0..=100.0).contains(&self.cpu_percent)
            && self.memory_total_bytes > 0
            && self.memory_used_bytes <= self.memory_total_bytes
            && self.disk_total_bytes > 0
            && self.disk_used_bytes <= self.disk_total_bytes
            && self.zed.as_ref().is_none_or(ZedActivity::valid)
    }
}

struct LastReport {
    signed_at: u64,
    received_at: u64,
    data: Report,
}

pub struct Pc {
    id: String,
    key: Vec<u8>,
    /// Standalone mode only: the latest report and replay watermark of this process.
    last: Mutex<Option<LastReport>>,
    /// Replicated mode: the latest report and replay watermark shared by every replica.
    store: Option<SharedStore>,
}

impl Pc {
    pub fn new(id: String, key: String) -> Self {
        Self {
            id,
            key: key.into_bytes(),
            last: Mutex::new(None),
            store: None,
        }
    }

    /// Keeps the latest report and the replay watermark in the shared store instead of process
    /// memory, so every replica serves the same report and rejects a replay accepted by another.
    pub fn with_store(mut self, store: Option<SharedStore>) -> Self {
        self.store = store;
        self
    }

    fn store_key(store: &SharedStore, id: &str) -> String {
        store.key(&format!("pc:{id}"))
    }
}

pub type SharedPc = Arc<Pc>;

/// The client reports every 10 seconds; four missed reports mean the PC is off or asleep. A longer
/// window kept showing CPU, RAM, and editor activity for minutes after the machine went away.
const ONLINE_WINDOW_SECONDS: u64 = 45;

/// Signed timestamps are accepted up to this far from the server clock.
const MAX_SKEW_SECONDS: u64 = 300;

/// Lifetime of the shared report and its replay watermark after the last accepted report. It must
/// outlast every timestamp still inside the skew window, or an expired watermark would let a
/// captured report be replayed; a week also keeps the last report visible across quiet periods.
const REPORT_TTL_SECONDS: u64 = 7 * 24 * 60 * 60;

/// Accepts the report only when its signed timestamp is newer than the stored watermark, and
/// stamps it with the store clock so every replica measures the online window the same way.
/// Returns the receive time, or -1 for a replayed or out-of-order report.
static INGEST: LazyLock<Script> = LazyLock::new(|| {
    Script::new(
        r"
local now = tonumber(redis.call('TIME')[1])
local previous = redis.call('HGET', KEYS[1], 'signed_at')
if previous and tonumber(ARGV[1]) <= tonumber(previous) then
  return -1
end
redis.call('HSET', KEYS[1], 'signed_at', ARGV[1], 'received_at', now, 'report', ARGV[2])
redis.call('EXPIRE', KEYS[1], ARGV[3])
return now
",
    )
});

/// Returns the store clock with the latest receive time and report, if any.
static STATUS: LazyLock<Script> = LazyLock::new(|| {
    Script::new(
        r"
local stored = redis.call('HMGET', KEYS[1], 'received_at', 'report')
return {redis.call('TIME')[1], stored[1], stored[2]}
",
    )
});

fn store_unavailable() -> (StatusCode, Json<Value>) {
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({"error":"PC store unavailable"})),
    )
}

fn snapshot(now: u64, received_at: u64, data: &Report) -> Value {
    json!({
        "online": now.saturating_sub(received_at) <= ONLINE_WINDOW_SECONDS,
        "lastSeen": received_at,
        "stats": data
    })
}

fn no_report() -> Value {
    json!({"online":false,"lastSeen":null,"stats":null})
}

/// Returns whether the shared watermark accepted the report.
async fn store_report(
    store: &SharedStore,
    id: &str,
    signed_at: u64,
    report: &Report,
) -> redis::RedisResult<bool> {
    let data = serde_json::to_string(report).expect("reports serialize");
    let mut connection = store.connection.clone();
    let mut invocation = INGEST.prepare_invoke();
    invocation
        .key(Pc::store_key(store, id))
        .arg(signed_at)
        .arg(data)
        .arg(REPORT_TTL_SECONDS);
    let received_at: i64 = invocation.invoke_async(&mut connection).await?;
    Ok(received_at >= 0)
}

async fn stored_status(store: &SharedStore, id: &str) -> Option<Value> {
    let mut connection = store.connection.clone();
    let mut invocation = STATUS.prepare_invoke();
    invocation.key(Pc::store_key(store, id));
    let (now, received_at, report): (u64, Option<u64>, Option<String>) =
        invocation.invoke_async(&mut connection).await.ok()?;
    match (received_at, report) {
        (Some(received_at), Some(report)) => {
            let data = serde_json::from_str::<Report>(&report).ok()?;
            Some(snapshot(now, received_at, &data))
        }
        (None, None) => Some(no_report()),
        _ => None,
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub async fn ingest(
    State(pc): State<SharedPc>,
    headers: HeaderMap,
    body: Bytes,
) -> (StatusCode, Json<Value>) {
    if body.len() > MAX_REPORT_BYTES {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({"error":"report too large"})),
        );
    }
    let unauthorized = || {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"invalid report signature"})),
        )
    };
    let Some(id) = headers.get("x-pc-id").and_then(|v| v.to_str().ok()) else {
        return unauthorized();
    };
    let Some(stamp) = headers.get("x-timestamp").and_then(|v| v.to_str().ok()) else {
        return unauthorized();
    };
    let Some(signature) = headers.get("x-signature").and_then(|v| v.to_str().ok()) else {
        return unauthorized();
    };
    let Ok(timestamp) = stamp.parse::<u64>() else {
        return unauthorized();
    };
    if id != pc.id || now().abs_diff(timestamp) > MAX_SKEW_SECONDS {
        return unauthorized();
    }
    let Ok(signature) = hex::decode(signature) else {
        return unauthorized();
    };
    let mut mac = HmacSha256::new_from_slice(&pc.key).expect("HMAC accepts every key length");
    mac.update(stamp.as_bytes());
    mac.update(b"\n");
    mac.update(id.as_bytes());
    mac.update(b"\n");
    mac.update(&body);
    if mac.verify_slice(&signature).is_err() {
        return unauthorized();
    }
    // Keep JSON decoding after authentication of the original signed bytes.
    let Ok(Json(report)) = Json::<Report>::from_bytes(&body) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid report"})),
        );
    };
    if !report.valid() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"invalid report"})),
        );
    }
    let accepted = (StatusCode::ACCEPTED, Json(json!({"status":"accepted"})));
    if let Some(store) = &pc.store {
        return match store_report(store, &pc.id, timestamp, &report).await {
            Ok(true) => accepted,
            Ok(false) => unauthorized(),
            Err(_) => store_unavailable(),
        };
    }
    let mut last = pc.last.lock().await;
    if last.as_ref().is_some_and(|old| timestamp <= old.signed_at) {
        return unauthorized();
    }
    *last = Some(LastReport {
        signed_at: timestamp,
        received_at: now(),
        data: report,
    });
    accepted
}

/// Fails with 503 only when the shared store is configured and unreachable or holds a corrupt
/// report; replicas never fall back to process memory.
pub async fn status(State(pc): State<SharedPc>) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if let Some(store) = &pc.store {
        return stored_status(store, &pc.id)
            .await
            .map(Json)
            .ok_or_else(store_unavailable);
    }
    let last = pc.last.lock().await;
    Ok(Json(match last.as_ref() {
        Some(report) => snapshot(now(), report.received_at, &report.data),
        None => no_report(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zed_activity_rejects_paths_and_control_characters() {
        let mut activity = ZedActivity {
            workspace: "site".into(),
            file: "main.rs".into(),
            active_seconds: 42,
            last_active_at: Some(1000),
            is_active: true,
            repo: Some("owner/repo".into()),
        };
        assert!(activity.valid());
        activity.repo = Some("invalid/repo/extra".into());
        assert!(!activity.valid());
        activity.repo = Some("owner/repo".into());
        activity.file = "../secret".into();
        assert!(!activity.valid());
        activity.file = "secret\n.env".into();
        assert!(!activity.valid());
        activity.file = "main.rs".into();
        activity.active_seconds = 86_401;
        assert!(activity.valid());
    }

    mod shared {
        use std::{
            net::SocketAddr,
            sync::atomic::{AtomicU32, Ordering},
            time::Duration,
        };

        use axum::{
            Router,
            routing::{get, post},
        };
        use tokio::{
            net::{TcpListener, TcpStream},
            task::{JoinHandle, JoinSet},
        };

        use super::super::*;

        const ID: &str = "main";
        const KEY: &str = "pc-test-key-pc-test-key-pc-test-";

        fn redis_url() -> String {
            std::env::var("TEST_REDIS_URL")
                .expect("TEST_REDIS_URL must point at a dedicated test Valkey")
        }

        fn namespace() -> String {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            format!(
                "pc-test-{}-{}-{}",
                std::process::id(),
                now(),
                NEXT.fetch_add(1, Ordering::SeqCst)
            )
        }

        async fn replica(url: &str, namespace: &str) -> String {
            let store = SharedStore::connect(url, namespace)
                .await
                .expect("test store connects");
            serve(Arc::new(
                Pc::new(ID.into(), KEY.into()).with_store(Some(store)),
            ))
            .await
        }

        async fn serve(pc: SharedPc) -> String {
            let app = Router::new()
                .route("/api/pc/report", post(ingest))
                .route("/api/stats/pc", get(status))
                .with_state(pc);
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
            url
        }

        fn body(cpu: f64) -> String {
            json!({"cpu_percent":cpu,"memory_used_bytes":20,"memory_total_bytes":100,
                "disk_used_bytes":30,"disk_total_bytes":100,"uptime_seconds":200,
                "zed":{"workspace":"upayan.dev","file":"pc.rs","active_seconds":60,"is_active":true}})
            .to_string()
        }

        fn sign(stamp: u64, id: &str, body: &str) -> String {
            let mut mac = HmacSha256::new_from_slice(KEY.as_bytes()).unwrap();
            mac.update(format!("{stamp}\n{id}\n{body}").as_bytes());
            hex::encode(mac.finalize().into_bytes())
        }

        async fn send_as(
            url: &str,
            id: &str,
            stamp: u64,
            signature: &str,
            body: &str,
        ) -> (StatusCode, Value) {
            let response = reqwest::Client::new()
                .post(format!("{url}/api/pc/report"))
                .header("X-PC-ID", id)
                .header("X-Timestamp", stamp.to_string())
                .header("X-Signature", signature)
                .body(body.to_owned())
                .send()
                .await
                .unwrap();
            (response.status(), response.json().await.unwrap())
        }

        async fn report(url: &str, stamp: u64, body: &str) -> StatusCode {
            send_as(url, ID, stamp, &sign(stamp, ID, body), body)
                .await
                .0
        }

        async fn pc_status(url: &str) -> (StatusCode, Value) {
            let response = reqwest::get(format!("{url}/api/stats/pc")).await.unwrap();
            (response.status(), response.json().await.unwrap())
        }

        #[tokio::test]
        async fn signed_report_at_size_limit_is_accepted() {
            let url = serve(Arc::new(Pc::new(ID.into(), KEY.into()))).await;
            let mut body = body(25.0);
            body.extend(std::iter::repeat_n(' ', 4096 - body.len()));

            assert_eq!(report(&url, now(), &body).await, StatusCode::ACCEPTED);
            let (_, pc) = pc_status(&url).await;
            assert_eq!(pc["stats"]["cpu_percent"], 25.0);
        }

        #[tokio::test]
        async fn oversized_signed_report_is_rejected_without_storage() {
            let url = serve(Arc::new(Pc::new(ID.into(), KEY.into()))).await;
            let mut body = body(25.0);
            body.extend(std::iter::repeat_n(' ', 4097 - body.len()));

            assert_eq!(
                report(&url, now(), &body).await,
                StatusCode::PAYLOAD_TOO_LARGE
            );
            let (_, pc) = pc_status(&url).await;
            assert_eq!(pc["online"], false);
            assert_eq!(pc["lastSeen"], Value::Null);
        }

        #[tokio::test]
        #[ignore = "requires TEST_REDIS_URL"]
        async fn replicas_share_latest_report_and_watermark() {
            let (url, namespace) = (redis_url(), namespace());
            let mut replicas = Vec::new();
            for _ in 0..3 {
                replicas.push(replica(&url, &namespace).await);
            }
            let stamp = now();
            assert_eq!(
                report(&replicas[0], stamp, &body(25.0)).await,
                StatusCode::ACCEPTED
            );
            for replica in &replicas[1..] {
                let (code, pc) = pc_status(replica).await;
                assert_eq!(code, StatusCode::OK);
                assert_eq!(pc["online"], true);
                assert_eq!(pc["stats"]["cpu_percent"], 25.0);
                assert_eq!(pc["stats"]["zed"]["file"], "pc.rs");
                assert!(pc["lastSeen"].as_u64().unwrap().abs_diff(now()) <= 5);
            }
            assert_eq!(
                report(&replicas[2], stamp + 1, &body(50.0)).await,
                StatusCode::ACCEPTED
            );
            assert_eq!(
                pc_status(&replicas[0]).await.1["stats"]["cpu_percent"],
                50.0
            );
            // A report signed before the shared watermark is a replay on every replica.
            assert_eq!(
                report(&replicas[1], stamp, &body(75.0)).await,
                StatusCode::UNAUTHORIZED
            );
            assert_eq!(
                report(&replicas[0], stamp + 1, &body(75.0)).await,
                StatusCode::UNAUTHORIZED
            );
            assert_eq!(
                pc_status(&replicas[1]).await.1["stats"]["cpu_percent"],
                50.0
            );
        }

        #[tokio::test]
        #[ignore = "requires TEST_REDIS_URL"]
        async fn concurrent_replay_is_accepted_once() {
            let (url, namespace) = (redis_url(), namespace());
            let mut replicas = Vec::new();
            for _ in 0..3 {
                replicas.push(replica(&url, &namespace).await);
            }
            let stamp = now();
            let body = body(10.0);
            let signature = sign(stamp, ID, &body);
            let mut sends = JoinSet::new();
            for replica in &replicas {
                for _ in 0..4 {
                    let (replica, body, signature) =
                        (replica.clone(), body.clone(), signature.clone());
                    sends.spawn(
                        async move { send_as(&replica, ID, stamp, &signature, &body).await.0 },
                    );
                }
            }
            let codes = sends.join_all().await;
            assert_eq!(
                codes
                    .iter()
                    .filter(|&&code| code == StatusCode::ACCEPTED)
                    .count(),
                1
            );
            assert!(
                codes
                    .iter()
                    .all(|&code| code == StatusCode::ACCEPTED || code == StatusCode::UNAUTHORIZED)
            );
        }

        #[tokio::test]
        #[ignore = "requires TEST_REDIS_URL"]
        async fn report_and_watermark_survive_restart() {
            let (url, namespace) = (redis_url(), namespace());
            let stamp = now();
            let body = body(33.0);
            let first = replica(&url, &namespace).await;
            assert_eq!(report(&first, stamp, &body).await, StatusCode::ACCEPTED);
            // A fresh store connection and Pc model a restarted API pod.
            let restarted = replica(&url, &namespace).await;
            let (code, pc) = pc_status(&restarted).await;
            assert_eq!(code, StatusCode::OK);
            assert_eq!(pc["online"], true);
            assert_eq!(pc["stats"]["cpu_percent"], 33.0);
            assert_eq!(
                report(&restarted, stamp, &body).await,
                StatusCode::UNAUTHORIZED
            );
        }

        #[tokio::test]
        #[ignore = "requires TEST_REDIS_URL"]
        async fn shared_mode_keeps_signature_and_report_validation() {
            let (url, namespace) = (redis_url(), namespace());
            let replica = replica(&url, &namespace).await;
            let body = body(20.0);
            let stamp = now();
            let invalid = json!({"error":"invalid report signature"});
            let cases = [
                (ID, stamp, "zz".to_owned()),
                (ID, stamp, sign(stamp + 1, ID, &body)),
                ("other", stamp, sign(stamp, "other", &body)),
                (ID, stamp - 301, sign(stamp - 301, ID, &body)),
                (ID, stamp + 301, sign(stamp + 301, ID, &body)),
            ];
            for (id, stamp, signature) in cases {
                let (code, error) = send_as(&replica, id, stamp, &signature, &body).await;
                assert_eq!(code, StatusCode::UNAUTHORIZED);
                assert_eq!(error, invalid);
            }
            let bad = body.replace("\"cpu_percent\":20.0", "\"cpu_percent\":200.0");
            assert_ne!(bad, body);
            assert_eq!(report(&replica, stamp, &bad).await, StatusCode::BAD_REQUEST);
            assert_eq!(
                pc_status(&replica).await,
                (
                    StatusCode::OK,
                    json!({"online":false,"lastSeen":null,"stats":null})
                )
            );
            // Rejected reports must not advance the watermark.
            assert_eq!(report(&replica, stamp, &body).await, StatusCode::ACCEPTED);
        }

        /// Forwards TCP to the test Valkey until killed, so a replica's store can go away.
        struct Proxy {
            accept: JoinHandle<()>,
            connections: Arc<std::sync::Mutex<Vec<JoinHandle<()>>>>,
        }

        impl Proxy {
            async fn start(upstream: String) -> (Self, SocketAddr) {
                let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
                let addr = listener.local_addr().unwrap();
                let connections = Arc::new(std::sync::Mutex::new(Vec::new()));
                let tracked = connections.clone();
                let accept = tokio::spawn(async move {
                    while let Ok((mut inbound, _)) = listener.accept().await {
                        let upstream = upstream.clone();
                        tracked.lock().unwrap().push(tokio::spawn(async move {
                            if let Ok(mut outbound) = TcpStream::connect(upstream).await {
                                let _ = tokio::io::copy_bidirectional(&mut inbound, &mut outbound)
                                    .await;
                            }
                        }));
                    }
                });
                (
                    Self {
                        accept,
                        connections,
                    },
                    addr,
                )
            }

            async fn kill(self) {
                self.accept.abort();
                let _ = self.accept.await;
                let connections = std::mem::take(&mut *self.connections.lock().unwrap());
                for connection in connections {
                    connection.abort();
                    let _ = connection.await;
                }
            }
        }

        /// Returns the store URL routed through `proxy`, and the upstream `host:port`.
        fn through(url: &str, proxy: SocketAddr) -> (String, String) {
            let (scheme, rest) = url.split_once("://").expect("TEST_REDIS_URL has a scheme");
            let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
            let (credentials, host) = match authority.rsplit_once('@') {
                Some((credentials, host)) => (format!("{credentials}@"), host),
                None => (String::new(), authority),
            };
            let upstream = if host.rsplit_once(':').is_some_and(|(_, port)| {
                !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())
            }) {
                host.to_owned()
            } else {
                format!("{host}:6379")
            };
            (format!("{scheme}://{credentials}{proxy}/{path}"), upstream)
        }

        #[tokio::test]
        #[ignore = "requires TEST_REDIS_URL"]
        async fn unavailable_store_fails_closed() {
            let (url, namespace) = (redis_url(), namespace());
            let (_, upstream) = through(&url, "127.0.0.1:1".parse().unwrap());
            let (proxy, addr) = Proxy::start(upstream).await;
            let (proxied, _) = through(&url, addr);
            let downed = replica(&proxied, &namespace).await;
            let stamp = now();
            assert_eq!(
                report(&downed, stamp, &body(15.0)).await,
                StatusCode::ACCEPTED
            );
            proxy.kill().await;

            let unavailable = json!({"error":"PC store unavailable"});
            let attempt = tokio::time::timeout(Duration::from_secs(30), async {
                let body = body(16.0);
                (
                    send_as(&downed, ID, stamp + 1, &sign(stamp + 1, ID, &body), &body).await,
                    pc_status(&downed).await,
                    send_as(&downed, ID, stamp + 2, "00", &body).await,
                )
            })
            .await
            .expect("store failure answers within 30 seconds");
            assert_eq!(
                attempt.0,
                (StatusCode::SERVICE_UNAVAILABLE, unavailable.clone())
            );
            assert_eq!(attempt.1, (StatusCode::SERVICE_UNAVAILABLE, unavailable));
            // Signatures are checked before the store, so forgeries still get 401.
            assert_eq!(attempt.2.0, StatusCode::UNAUTHORIZED);

            // Nothing was written or kept locally while the store was down.
            let healthy = replica(&url, &namespace).await;
            assert_eq!(pc_status(&healthy).await.1["stats"]["cpu_percent"], 15.0);
            assert_eq!(
                report(&healthy, stamp + 1, &body(16.0)).await,
                StatusCode::ACCEPTED
            );
        }
    }
}
