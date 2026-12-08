//! DevJourney's coordinator-backed mode: every replica shares one bounded contents cache, one
//! rolling-hour GitHub budget, one cooldown and one fenced fetch lease per configured repository.

use super::{
    BUDGET_WINDOW, CACHE_TTL, FETCH_TIMEOUT, INVALIDATION_TTL, MAX_CACHE_BYTES, MAX_DELIVERIES,
    MAX_ENTRIES, ProxyReply, entry_ttl,
};
use crate::store::SharedStore;
use axum::{body::Bytes, http::StatusCode};
use redis::{FromRedisValue, Script, ScriptInvocation};
use std::{sync::LazyLock, time::Duration};

/// Each coordinator round trip is bounded; a slow or absent store fails closed.
pub(super) const STORE_TIMEOUT: Duration = Duration::from_secs(2);
/// Outlives the upstream fetch plus the admission and publication round trips around it.
pub(super) const LEASE_TTL: Duration =
    Duration::from_secs(FETCH_TIMEOUT.as_secs() + 2 * STORE_TIMEOUT.as_secs());
/// How often a waiting replica re-checks for the lease owner's published result.
pub(super) const POLL: Duration = Duration::from_millis(50);
/// Far above any real delay, yet exact in Lua's doubles and valid for Redis `PX`.
const MAX_MILLIS: u64 = 1 << 53;

static ADMIT: LazyLock<Script> = LazyLock::new(|| Script::new(include_str!("admit.lua")));
static PUBLISH: LazyLock<Script> = LazyLock::new(|| Script::new(include_str!("publish.lua")));
static INVALIDATE: LazyLock<Script> = LazyLock::new(|| Script::new(include_str!("invalidate.lua")));

pub(super) struct SharedCache {
    pub(super) store: SharedStore,
    pub(super) keys: Keys,
}

pub(super) struct Keys {
    pub(super) body: String,
    pub(super) meta: String,
    pub(super) order: String,
    pub(super) cooldown: String,
    pub(super) calls: String,
    pub(super) lease: String,
    pub(super) fence: String,
    pub(super) deliveries: String,
}

pub(super) enum Admission {
    /// Cached contents (including cached failures), an active cooldown, or a spent budget.
    Ready(ProxyReply),
    /// No answer yet: a peek found a miss, or another replica holds the fetch lease.
    Pending,
    /// One budget unit is spent and this caller holds the fetch lease under this fencing token.
    Reserved(i64),
}

/// The configured coordinator failed or timed out. Callers answer 503 and never fall back to
/// per-process state, which would multiply the budget by the replica count.
#[derive(Debug)]
pub(super) struct Unavailable;

impl From<Unavailable> for ProxyReply {
    fn from(_: Unavailable) -> Self {
        ProxyReply::error(
            StatusCode::SERVICE_UNAVAILABLE,
            "GitHub contents cache unavailable",
            Some(Duration::from_secs(5)),
        )
    }
}

impl SharedCache {
    /// `scope` identifies the configured repository, so repositories never share keys.
    pub(super) fn new(store: SharedStore, scope: &str) -> Self {
        let key = |name: &str| store.key(&format!("{scope}:{name}"));
        let keys = Keys {
            body: key("cache:body"),
            meta: key("cache:meta"),
            order: key("cache:order"),
            cooldown: key("cooldown"),
            calls: key("calls"),
            lease: key("lease"),
            fence: key("fence"),
            deliveries: key("deliveries"),
        };
        Self { store, keys }
    }

    /// Answers from the shared cache, cooldown or budget. With `reserve`, an otherwise unanswered
    /// read also spends one budget unit and takes the fetch lease, unless another replica has it.
    pub(super) async fn admit(
        &self,
        path: &str,
        budget: usize,
        reserve: bool,
    ) -> Result<Admission, Unavailable> {
        let keys = &self.keys;
        let mut invocation = ADMIT.prepare_invoke();
        invocation
            .key(&keys.body)
            .key(&keys.meta)
            .key(&keys.order)
            .key(&keys.cooldown)
            .key(&keys.calls)
            .key(&keys.lease)
            .key(&keys.fence)
            .arg(path)
            .arg(budget)
            .arg(millis(BUDGET_WINDOW))
            .arg(millis(LEASE_TTL))
            .arg(if reserve { "1" } else { "0" });
        let (kind, a, b, body): (i64, i64, i64, Vec<u8>) = self.invoke(&invocation).await?;
        let delay = |ms: i64| u64::try_from(ms).ok().map(Duration::from_millis);
        Ok(match kind {
            0 => Admission::Ready(ProxyReply {
                status: u16::try_from(a)
                    .ok()
                    .and_then(|code| StatusCode::from_u16(code).ok())
                    .ok_or(Unavailable)?,
                body: Bytes::from(body),
                retry_after: delay(b),
            }),
            1 => Admission::Ready(ProxyReply::error(
                StatusCode::SERVICE_UNAVAILABLE,
                "GitHub contents temporarily unavailable",
                delay(a),
            )),
            2 => Admission::Ready(ProxyReply::error(
                StatusCode::TOO_MANY_REQUESTS,
                "GitHub contents request budget exhausted",
                delay(a),
            )),
            3 => Admission::Pending,
            4 => Admission::Reserved(a),
            _ => return Err(Unavailable),
        })
    }

    /// Caches `reply` only while `token` still owns the lease, then releases it; a fenced-out
    /// owner keeps its reply to itself. A cooldown is recorded either way and only lengthens.
    pub(super) async fn publish(
        &self,
        path: &str,
        token: i64,
        reply: &ProxyReply,
        cooldown: Option<Duration>,
    ) -> Result<(), Unavailable> {
        let keys = &self.keys;
        let mut invocation = PUBLISH.prepare_invoke();
        invocation
            .key(&keys.body)
            .key(&keys.meta)
            .key(&keys.order)
            .key(&keys.cooldown)
            .key(&keys.lease)
            .arg(path)
            .arg(token)
            .arg(reply.status.as_u16())
            .arg(reply.retry_after.map_or(-1, |delay| millis(delay) as i64))
            .arg(millis(entry_ttl(reply.status)))
            .arg(cooldown.map_or(0, millis))
            .arg(&reply.body[..])
            .arg(MAX_ENTRIES)
            .arg(MAX_CACHE_BYTES)
            .arg(millis(CACHE_TTL));
        self.invoke::<i64>(&invocation).await.map(|_| ())
    }

    /// Records one authenticated push and drops the shared contents and fetch lease, so every
    /// replica refetches. `delivery` is the hex SHA-256 of the signed raw body, never an unsigned
    /// header. A delivery already recorded in the window returns `false` and changes nothing.
    pub(super) async fn invalidate(&self, delivery: &str) -> Result<bool, Unavailable> {
        let keys = &self.keys;
        let mut invocation = INVALIDATE.prepare_invoke();
        invocation
            .key(&keys.body)
            .key(&keys.meta)
            .key(&keys.order)
            .key(&keys.lease)
            .key(&keys.deliveries)
            .arg(delivery)
            .arg(millis(INVALIDATION_TTL))
            .arg(MAX_DELIVERIES);
        self.invoke::<i64>(&invocation)
            .await
            .map(|applied| applied == 1)
    }

    async fn invoke<T: FromRedisValue>(
        &self,
        invocation: &ScriptInvocation<'_>,
    ) -> Result<T, Unavailable> {
        let mut connection = self.store.connection.clone();
        match tokio::time::timeout(STORE_TIMEOUT, invocation.invoke_async(&mut connection)).await {
            Ok(Ok(value)) => Ok(value),
            _ => Err(Unavailable),
        }
    }
}

/// Positive whole milliseconds, rounded up so a delay never shortens.
fn millis(delay: Duration) -> u64 {
    let rounded = delay.as_millis() + u128::from(!delay.subsec_nanos().is_multiple_of(1_000_000));
    u64::try_from(rounded)
        .unwrap_or(MAX_MILLIS)
        .clamp(1, MAX_MILLIS)
}
