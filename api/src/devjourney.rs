use axum::{
    Json,
    body::Bytes,
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::sync::{Mutex, Semaphore};

use crate::store::SharedStore;
use shared::{Admission, LEASE_TTL, POLL, SharedCache, Unavailable};

mod shared;
pub(crate) mod webhook;

const CACHE_TTL: Duration = Duration::from_secs(3600);
const ERROR_TTL: Duration = Duration::from_secs(30);
const BUDGET_WINDOW: Duration = Duration::from_secs(3600);
const MAX_ENTRIES: usize = 64;
const MAX_CACHE_BYTES: usize = 16 * 1024 * 1024;
const MAX_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
const MAX_PENDING: usize = 16;
const FETCH_TIMEOUT: Duration = Duration::from_secs(8);
const INVALIDATION_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_DELIVERIES: usize = 1024;

pub struct DevJourney {
    client: reqwest::Client,
    repo_url: String,
    repository: String,
    webhook: Option<webhook::Config>,
    token: Option<String>,
    state: Mutex<ProxyState>,
    // Serialize cache misses so duplicate reads share their result and a throttling response stops
    // the next request before it spends quota. Cache hits never wait for this network-I/O gate.
    fetch_gate: Mutex<()>,
    pending: Semaphore,
    /// Identifies the configured repository inside the shared coordinator.
    scope: String,
    /// With a coordinator, its cache, budget, cooldown and fetch lease replace `state` for every
    /// replica, and `fetch_gate` only keeps this process's waiters from polling it concurrently.
    shared: Option<SharedCache>,
}

#[derive(Default)]
struct ProxyState {
    cache: HashMap<String, CacheEntry>,
    cache_bytes: usize,
    calls: VecDeque<Instant>,
    cooldown: Option<(Instant, Duration)>,
    generation: u64,
    deliveries: VecDeque<(String, Instant)>,
}

struct CacheEntry {
    at: Instant,
    ttl: Duration,
    reply: ProxyReply,
}

#[derive(Clone)]
struct ProxyReply {
    status: StatusCode,
    body: Bytes,
    retry_after: Option<Duration>,
}

impl ProxyReply {
    fn error(status: StatusCode, message: &'static str, retry_after: Option<Duration>) -> Self {
        Self {
            status,
            body: Bytes::from(json!({"error":message}).to_string()),
            retry_after,
        }
    }
}

fn busy() -> ProxyReply {
    ProxyReply::error(
        StatusCode::SERVICE_UNAVAILABLE,
        "GitHub contents proxy busy",
        Some(Duration::from_secs(1)),
    )
}

fn entry_ttl(status: StatusCode) -> Duration {
    if status.is_success() {
        CACHE_TTL
    } else {
        ERROR_TTL
    }
}

impl IntoResponse for ProxyReply {
    fn into_response(self) -> Response {
        let mut response = (self.status, self.body).into_response();
        response.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        if !self.status.is_success() {
            response
                .headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        }
        if let Some(delay) = self.retry_after {
            // Round up: clients must not retry before the window or cooldown expires.
            let seconds = delay
                .as_secs()
                .saturating_add(u64::from(delay.subsec_nanos() > 0))
                .max(1);
            if let Ok(value) = HeaderValue::try_from(seconds.to_string()) {
                response.headers_mut().insert(header::RETRY_AFTER, value);
            }
        }
        response
    }
}

impl ProxyState {
    fn ready(&mut self, path: &str, budget: usize) -> Option<ProxyReply> {
        if let Some(entry) = self.cache.get(path)
            && entry.at.elapsed() < entry.ttl
        {
            return Some(entry.reply.clone());
        }
        if let Some((at, delay)) = self.cooldown
            && at.elapsed() < delay
        {
            return Some(ProxyReply::error(
                StatusCode::SERVICE_UNAVAILABLE,
                "GitHub contents temporarily unavailable",
                Some(delay.saturating_sub(at.elapsed())),
            ));
        }
        while self
            .calls
            .front()
            .is_some_and(|at| at.elapsed() >= BUDGET_WINDOW)
        {
            self.calls.pop_front();
        }
        if self.calls.len() >= budget {
            return Some(ProxyReply::error(
                StatusCode::TOO_MANY_REQUESTS,
                "GitHub contents request budget exhausted",
                self.calls
                    .front()
                    .map(|at| BUDGET_WINDOW.saturating_sub(at.elapsed())),
            ));
        }
        None
    }

    fn insert(&mut self, path: String, reply: ProxyReply) {
        self.cache.retain(|_, entry| entry.at.elapsed() < entry.ttl);
        self.cache.remove(&path);
        self.cache_bytes = self
            .cache
            .values()
            .map(|entry| entry.reply.body.len())
            .sum();
        while self.cache.len() >= MAX_ENTRIES
            || self.cache_bytes + reply.body.len() > MAX_CACHE_BYTES
        {
            let Some(oldest) = self
                .cache
                .iter()
                .min_by_key(|(_, entry)| entry.at)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            if let Some(old) = self.cache.remove(&oldest) {
                self.cache_bytes -= old.reply.body.len();
            }
        }
        self.cache_bytes += reply.body.len();
        self.cache.insert(
            path,
            CacheEntry {
                at: Instant::now(),
                ttl: entry_ttl(reply.status),
                reply,
            },
        );
    }
}

#[derive(Deserialize)]
pub struct PathQuery {
    path: Option<String>,
}

impl DevJourney {
    pub fn new(
        client: reqwest::Client,
        owner: String,
        repo: String,
        token: Option<String>,
        api_base: String,
    ) -> Self {
        Self {
            client,
            repository: format!("{owner}/{repo}"),
            webhook: None,
            scope: format!(
                "devjourney:{}/{}",
                utf8_percent_encode(&owner, NON_ALPHANUMERIC),
                utf8_percent_encode(&repo, NON_ALPHANUMERIC)
            ),
            repo_url: format!(
                "{}/repos/{}/{}/contents",
                api_base.trim_end_matches('/'),
                owner,
                repo
            ),
            token,
            state: Mutex::new(ProxyState::default()),
            fetch_gate: Mutex::new(()),
            pending: Semaphore::new(MAX_PENDING),
            shared: None,
        }
    }

    /// Shares the contents cache, hourly budget, cooldown and fetch lease with every replica that
    /// uses `store`. Without a store, this process keeps its own state.
    pub fn with_store(mut self, store: Option<SharedStore>) -> Self {
        self.shared = store.map(|store| SharedCache::new(store, &self.scope));
        self
    }

    pub fn with_webhook(mut self, secret: Option<String>) -> Result<Self, &'static str> {
        self.webhook = secret.map(webhook::Config::new).transpose()?;
        Ok(self)
    }

    async fn invalidate(&self, delivery: &str) -> Result<bool, Unavailable> {
        if let Some(shared) = &self.shared {
            return shared.invalidate(delivery).await;
        }
        let mut state = self.state.lock().await;
        let now = Instant::now();
        while state
            .deliveries
            .front()
            .is_some_and(|(_, at)| now.duration_since(*at) >= INVALIDATION_TTL)
        {
            state.deliveries.pop_front();
        }
        if state.deliveries.iter().any(|(seen, _)| seen == delivery) {
            return Ok(false);
        }
        if state.deliveries.len() >= MAX_DELIVERIES {
            state.deliveries.pop_front();
        }
        state.deliveries.push_back((delivery.to_owned(), now));
        state.generation = state.generation.wrapping_add(1);
        state.cache.clear();
        state.cache_bytes = 0;
        Ok(true)
    }

    fn url(&self, path: Option<&str>) -> Result<String, &'static str> {
        let Some(path) = path.filter(|p| !p.is_empty()) else {
            return Ok(self.repo_url.clone());
        };
        if path.len() > 1024
            || path.starts_with('/')
            || path.ends_with('/')
            || path.contains('\\')
            || path.contains('\0')
        {
            return Err("invalid path");
        }
        let mut url = self.repo_url.clone();
        for segment in path.split('/') {
            if segment.is_empty() || segment == "." || segment == ".." {
                return Err("invalid path");
            }
            url.push('/');
            url.push_str(&utf8_percent_encode(segment, NON_ALPHANUMERIC).to_string());
        }
        Ok(url)
    }

    async fn read(&self, path: String, url: String) -> ProxyReply {
        // These are aggregate budgets, not per-path/IP limits that visitors can evade. Standalone,
        // each process has its own; with a coordinator, every replica spends the same one.
        let budget = if self.token.is_some() { 300 } else { 30 };
        if let Some(shared) = &self.shared {
            return self
                .read_shared(shared, &path, url, budget)
                .await
                .unwrap_or_else(ProxyReply::from);
        }
        if let Some(reply) = self.state.lock().await.ready(&path, budget) {
            return reply;
        }
        let Ok(_pending) = self.pending.try_acquire() else {
            return busy();
        };
        let _gate = self.fetch_gate.lock().await;
        let generation = {
            let mut state = self.state.lock().await;
            if let Some(reply) = state.ready(&path, budget) {
                return reply;
            }
            // Reserve quota before network I/O. Cancellation never refunds an attempted request.
            state.calls.push_back(Instant::now());
            state.generation
        };
        let (reply, cooldown) = self.fetch(url).await;
        let mut state = self.state.lock().await;
        if let Some(delay) = cooldown {
            state.cooldown = Some((Instant::now(), delay));
        }
        if generation == state.generation {
            state.insert(path, reply.clone());
        }
        reply
    }

    /// The standalone flow, coordinated across replicas: answer without waiting when possible,
    /// then queue for the repository's single fetch lease until the owner publishes or it expires.
    /// Any coordinator failure fails closed; there is no per-process fallback.
    async fn read_shared(
        &self,
        shared: &SharedCache,
        path: &str,
        url: String,
        budget: usize,
    ) -> Result<ProxyReply, Unavailable> {
        if let Admission::Ready(reply) = shared.admit(path, budget, false).await? {
            return Ok(reply);
        }
        let Ok(_pending) = self.pending.try_acquire() else {
            return Ok(busy());
        };
        // Long enough to outlast a lease that a cancelled or crashed owner left to expire.
        let deadline = tokio::time::Instant::now() + LEASE_TTL;
        let Ok(_gate) = tokio::time::timeout_at(deadline, self.fetch_gate.lock()).await else {
            return Ok(busy());
        };
        loop {
            match shared.admit(path, budget, true).await? {
                Admission::Ready(reply) => return Ok(reply),
                Admission::Reserved(token) => {
                    let (reply, cooldown) = self.fetch(url).await;
                    shared.publish(path, token, &reply, cooldown).await?;
                    return Ok(reply);
                }
                Admission::Pending => {
                    let now = tokio::time::Instant::now();
                    if now >= deadline {
                        return Ok(busy());
                    }
                    tokio::time::sleep_until(deadline.min(now + POLL)).await;
                }
            }
        }
    }

    async fn fetch(&self, url: String) -> (ProxyReply, Option<Duration>) {
        let mut request = self
            .client
            .get(url)
            .timeout(FETCH_TIMEOUT)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .header(reqwest::header::USER_AGENT, "upayan.dev-devjourney-proxy")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(token) = &self.token {
            request = request.bearer_auth(token);
        }
        let mut response = match request.send().await {
            Ok(response) => response,
            Err(_) => {
                return (
                    ProxyReply::error(
                        StatusCode::BAD_GATEWAY,
                        "GitHub unavailable",
                        Some(ERROR_TTL),
                    ),
                    Some(ERROR_TTL),
                );
            }
        };
        let status = response.status();
        let throttled = status == StatusCode::FORBIDDEN || status == StatusCode::TOO_MANY_REQUESTS;
        let exhausted = response
            .headers()
            .get("x-ratelimit-remaining")
            .is_some_and(|value| value == "0");
        let cooldown = if throttled || exhausted {
            Some(throttle_delay(response.headers()))
        } else if !status.is_success() && status != StatusCode::NOT_FOUND {
            Some(ERROR_TTL)
        } else {
            None
        };
        if !status.is_success() {
            return (
                ProxyReply {
                    status,
                    body: Bytes::from(
                        json!({"error":"GitHub contents request failed","status":status.as_u16()})
                            .to_string(),
                    ),
                    retry_after: cooldown,
                },
                cooldown,
            );
        }
        let mut bytes = Vec::new();
        loop {
            match response.chunk().await {
                Ok(Some(chunk))
                    if bytes.len().saturating_add(chunk.len()) <= MAX_RESPONSE_BYTES =>
                {
                    bytes.extend_from_slice(&chunk);
                }
                Ok(Some(_)) => {
                    return (
                        ProxyReply::error(
                            StatusCode::BAD_GATEWAY,
                            "GitHub contents too large",
                            Some(ERROR_TTL),
                        ),
                        Some(cooldown.unwrap_or_default().max(ERROR_TTL)),
                    );
                }
                Ok(None) => break,
                Err(_) => {
                    return (
                        ProxyReply::error(
                            StatusCode::BAD_GATEWAY,
                            "GitHub response failed",
                            Some(ERROR_TTL),
                        ),
                        Some(cooldown.unwrap_or_default().max(ERROR_TTL)),
                    );
                }
            }
        }
        if serde_json::from_slice::<Value>(&bytes).is_err() {
            return (
                ProxyReply::error(
                    StatusCode::BAD_GATEWAY,
                    "Invalid GitHub response",
                    Some(ERROR_TTL),
                ),
                Some(cooldown.unwrap_or_default().max(ERROR_TTL)),
            );
        }
        (
            ProxyReply {
                status: StatusCode::OK,
                body: Bytes::from(bytes),
                retry_after: None,
            },
            cooldown,
        )
    }
}

/// GitHub documents Retry-After as seconds and X-RateLimit-Reset as Unix seconds. Keep the longer
/// delay if both are present; absent or unusable headers still pause all misses for a minute.
fn throttle_delay(headers: &HeaderMap) -> Duration {
    let seconds = |name| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok())
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let reset = if headers
        .get("x-ratelimit-remaining")
        .is_some_and(|v| v == "0")
    {
        seconds("x-ratelimit-reset")
            .map(|reset| reset.saturating_sub(now).saturating_add(1))
            .unwrap_or(0)
    } else {
        0
    };
    Duration::from_secs(seconds("retry-after").unwrap_or(0).max(reset).max(60))
}

pub async fn proxy(
    State(proxy): State<Arc<DevJourney>>,
    Query(query): Query<PathQuery>,
) -> Response {
    let url = match proxy.url(query.path.as_deref()) {
        Ok(url) => url,
        Err(error) => {
            return (StatusCode::BAD_REQUEST, Json(json!({"error":error}))).into_response();
        }
    };
    proxy
        .read(query.path.unwrap_or_default(), url)
        .await
        .into_response()
}

pub fn valid_repo_part(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
}

#[cfg(test)]
mod tests;
