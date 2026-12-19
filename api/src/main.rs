mod devjourney;
mod discord;
mod github;
mod pc;
mod spotify;
mod store;

use std::{
    env,
    future::Future,
    net::SocketAddr,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{HeaderValue, StatusCode, header},
    response::IntoResponse,
    routing::{get, post},
};
use serde::Serialize;
use serde_json::{Value, json};
use tokio::sync::Mutex;
use tower_http::cors::CorsLayer;

use store::SharedStore;

type CachedValue = Result<Arc<Value>, String>;

struct Cache {
    value: Mutex<Option<(Instant, CachedValue)>>,
    ttl: Duration,
    error_ttl: Duration,
    shared: Option<SharedStore>,
    key: &'static str,
}

impl Cache {
    fn new(ttl: Duration) -> Self {
        Self::with_error_ttl(ttl, ttl)
    }

    fn with_error_ttl(ttl: Duration, error_ttl: Duration) -> Self {
        Self {
            value: Mutex::new(None),
            ttl,
            error_ttl,
            shared: None,
            key: "",
        }
    }

    fn with_store(mut self, key: &'static str, shared: Option<SharedStore>) -> Self {
        self.key = key;
        self.shared = shared;
        self
    }

    fn ttl_for(&self, value: &CachedValue) -> Duration {
        if value.is_ok() {
            self.ttl
        } else {
            self.error_ttl
        }
    }

    async fn get<F, Fut, T>(&self, fetch: F) -> Result<Arc<Value>, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, String>>,
        T: Serialize,
    {
        if let Some(shared) = &self.shared {
            return shared
                .cached(self.key, self.ttl, self.error_ttl, fetch)
                .await;
        }
        let mut slot = self.value.lock().await;
        if let Some((at, value)) = slot.as_ref()
            && at.elapsed() < self.ttl_for(value)
        {
            return value.clone();
        }
        let value = fetch().await.and_then(|data| {
            serde_json::to_value(data)
                .map(Arc::new)
                .map_err(|_| "serialization failed".to_owned())
        });
        *slot = Some((Instant::now(), value.clone()));
        value
    }
}

struct AppState {
    spotify: Option<spotify::Spotify>,
    discord: Option<discord::Discord>,
    github: Option<github::GitHub>,
    pc: Option<pc::SharedPc>,
    devjourney: Arc<devjourney::DevJourney>,
    spotify_cache: Cache,
    discord_cache: Cache,
    github_cache: Cache,
    shared: Option<SharedStore>,
}

type Shared = Arc<AppState>;

async fn spotify_data(state: &AppState) -> Option<Result<Arc<Value>, String>> {
    match &state.spotify {
        Some(provider) => Some(state.spotify_cache.get(|| provider.fetch()).await),
        None => None,
    }
}

async fn discord_data(state: &AppState) -> Option<Result<Arc<Value>, String>> {
    match &state.discord {
        Some(provider) => Some(state.discord_cache.get(|| provider.fetch()).await),
        None => None,
    }
}

fn provider_result(result: Option<Result<Arc<Value>, String>>) -> (StatusCode, Json<Value>) {
    match result {
        Some(Ok(data)) => (StatusCode::OK, Json(json!({ "data": data, "error": null }))),
        Some(Err(error)) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "data": null, "error": error })),
        ),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "data": null, "error": "provider not configured" })),
        ),
    }
}

async fn spotify_route(State(state): State<Shared>) -> impl IntoResponse {
    provider_result(spotify_data(&state).await)
}

async fn discord_route(State(state): State<Shared>) -> impl IntoResponse {
    provider_result(discord_data(&state).await)
}

async fn pc_route(State(state): State<Shared>) -> impl IntoResponse {
    match &state.pc {
        Some(pc) => match pc::status(State(pc.clone())).await {
            Ok(data) => (StatusCode::OK, data).into_response(),
            Err(error) => error.into_response(),
        },
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":"PC not configured"})),
        )
            .into_response(),
    }
}

async fn github_route(State(state): State<Shared>) -> axum::response::Response {
    let Some(provider) = &state.github else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":"github contributions not configured"})),
        )
            .into_response();
    };
    match state.github_cache.get(|| provider.fetch()).await {
        Ok(data) => (StatusCode::OK, Json(data)).into_response(),
        Err(error) => (StatusCode::BAD_GATEWAY, Json(json!({ "error": error }))).into_response(),
    }
}

async fn stats(State(state): State<Shared>) -> impl IntoResponse {
    let pc_snapshot = async {
        match &state.pc {
            Some(pc) => match pc::status(State(pc.clone())).await {
                Ok(data) => data.0,
                Err(_) => {
                    json!({"online":false,"lastSeen":null,"stats":null,"error":"PC store unavailable"})
                }
            },
            None => json!({"online":false,"lastSeen":null,"stats":null}),
        }
    };
    let (spotify, discord, pc_data) =
        tokio::join!(spotify_data(&state), discord_data(&state), pc_snapshot);
    let failed =
        !matches!(spotify, Some(Ok(_))) && !matches!(discord, Some(Ok(_))) && state.pc.is_none();
    let (spotify_data, spotify_error) = split(spotify);
    let (discord_data, discord_error) = split(discord);
    let status = if failed {
        StatusCode::BAD_GATEWAY
    } else {
        StatusCode::OK
    };
    (
        status,
        Json(json!({
            "spotify": spotify_data,
            "discord": discord_data,
            "pc": pc_data,
            "errors": { "spotify": spotify_error, "discord": discord_error },
            "timestamp": SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
        })),
    )
}

fn split(result: Option<Result<Arc<Value>, String>>) -> (Option<Arc<Value>>, Option<String>) {
    match result {
        Some(Ok(value)) => (Some(value), None),
        Some(Err(error)) => (None, Some(error)),
        None => (None, Some("provider not configured".to_owned())),
    }
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

async fn ready(State(state): State<Shared>) -> impl IntoResponse {
    if let Some(shared) = &state.shared
        && shared.ping().await.is_err()
    {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":"shared state unavailable"})),
        );
    }
    (StatusCode::OK, Json(json!({"status":"ready"})))
}

/// Called only by Traefik ForwardAuth; the public Ingress deliberately has no /internal route.
async fn ingress_admit(State(state): State<Shared>) -> axum::response::Response {
    let Some(shared) = &state.shared else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":"shared ingress not configured"})),
        )
            .into_response();
    };
    match shared.admit().await {
        Ok(0) => StatusCode::NO_CONTENT.into_response(),
        Ok(delay) => (
            StatusCode::TOO_MANY_REQUESTS,
            [(header::RETRY_AFTER, delay.div_ceil(1000).to_string())],
            Json(json!({"error":"API ingress request budget exhausted"})),
        )
            .into_response(),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({"error":"shared ingress unavailable"})),
        )
            .into_response(),
    }
}

fn router(state: Shared, origin: Option<HeaderValue>) -> Router {
    let mut app = Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/internal/admit", get(ingress_admit))
        .route("/api/stats", get(stats))
        .route("/api/stats/spotify", get(spotify_route))
        .route("/api/stats/discord", get(discord_route))
        .route("/api/stats/pc", get(pc_route))
        .route("/api/github/contributions", get(github_route))
        .with_state(state.clone());
    app = app.merge(
        Router::new()
            .route("/devjourney", get(devjourney::proxy))
            .route(
                "/devjourney/webhook",
                post(devjourney::webhook::receive)
                    .layer(DefaultBodyLimit::max(devjourney::webhook::MAX_BODY_BYTES)),
            )
            .with_state(state.devjourney.clone()),
    );
    if let Some(pc) = &state.pc {
        app = app.merge(
            Router::new()
                .route("/api/pc/report", post(pc::ingest))
                .layer(DefaultBodyLimit::max(pc::MAX_REPORT_BYTES))
                .with_state(pc.clone()),
        );
    }
    if let Some(origin) = origin {
        app = app.layer(
            CorsLayer::new()
                .allow_origin(origin)
                .allow_methods([axum::http::Method::GET])
                .allow_headers([header::CONTENT_TYPE]),
        );
    }
    app
}

/// Upstream base URL from `var`, or `default`. Requests carry credentials (Spotify and GitHub
/// tokens) and account IDs, so an override must use HTTPS; plain HTTP is only for loopback tests.
fn upstream_base(var: &str, default: &str) -> Result<String, String> {
    match env::var(var) {
        Ok(value) => check_upstream(var, value),
        Err(_) => Ok(default.to_owned()),
    }
}

fn check_upstream(var: &str, value: String) -> Result<String, String> {
    let url = reqwest::Url::parse(&value).map_err(|_| format!("{var} must be a valid URL"))?;
    let loopback = match url.host_str() {
        Some("localhost") => true,
        Some(host) => host
            .trim_matches(['[', ']'])
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback()),
        None => false,
    };
    match url.scheme() {
        "https" if url.host_str().is_some() => Ok(value),
        "http" if loopback => Ok(value),
        _ => Err(format!("{var} must use HTTPS except for a loopback host")),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let shared = match env::var("REDIS_URL").ok().filter(|value| !value.is_empty()) {
        Some(url) => Some(
            SharedStore::connect(
                &url,
                &env::var("REDIS_NAMESPACE").unwrap_or_else(|_| "upayan-v6".to_owned()),
            )
            .await?,
        ),
        None => None,
    };
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let id = env::var("SPOTIFY_CLIENT_ID").unwrap_or_default();
    let secret = env::var("SPOTIFY_CLIENT_SECRET").unwrap_or_default();
    let refresh = env::var("SPOTIFY_REFRESH_TOKEN").unwrap_or_default();
    let spotify = if id.is_empty() && secret.is_empty() && refresh.is_empty() {
        None
    } else if id.is_empty() || secret.is_empty() || refresh.is_empty() {
        return Err(
            "Spotify requires SPOTIFY_CLIENT_ID, SPOTIFY_CLIENT_SECRET, and SPOTIFY_REFRESH_TOKEN"
                .into(),
        );
    } else {
        Some(spotify::Spotify::new(
            client.clone(),
            id,
            secret,
            refresh,
            upstream_base("SPOTIFY_API_BASE", "https://api.spotify.com/v1")?,
            upstream_base(
                "SPOTIFY_TOKEN_URL",
                "https://accounts.spotify.com/api/token",
            )?,
        ))
    };
    let discord_id = env::var("DISCORD_USER_ID").ok().filter(|id| !id.is_empty());
    if discord_id
        .as_ref()
        .is_some_and(|id| !id.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err("DISCORD_USER_ID must contain only digits".into());
    }
    let discord_base = upstream_base("DISCORD_API_BASE", "https://api.lanyard.rest/v1")?;
    let discord = discord_id.map(|id| discord::Discord::new(client.clone(), id, discord_base));
    let pc_id = env::var("PC_ID").unwrap_or_else(|_| "main".to_owned());
    let pc_key = env::var("SIGNING_KEY").unwrap_or_default();
    let pc = if pc_key.is_empty() {
        None
    } else if pc_id.is_empty()
        || pc_id.len() > 64
        || !pc_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        || pc_key.len() < 32
    {
        return Err("PC_ID must be 1-64 letters, digits, hyphens, or underscores; SIGNING_KEY needs at least 32 bytes".into());
    } else {
        Some(Arc::new(
            pc::Pc::new(pc_id, pc_key).with_store(shared.clone()),
        ))
    };
    let github_user = env::var("GITHUB_USER")
        .ok()
        .filter(|user| !user.is_empty())
        .unwrap_or_else(|| "upayanmazumder".to_owned());
    if !github::valid_login(&github_user) {
        return Err("GITHUB_USER must be 1-39 letters, digits, or hyphens".into());
    }
    let github_base = upstream_base("GITHUB_API_BASE", "https://api.github.com")?;
    let github = env::var("GITHUB_TOKEN")
        .ok()
        .filter(|token| !token.is_empty())
        .map(|token| github::GitHub::new(client.clone(), github_user, token, github_base));
    if spotify.is_none() && discord.is_none() && github.is_none() && pc.is_none() {
        return Err("configure Spotify, Discord, GitHub contributions, or PC reporting".into());
    }
    let origin = env::var("CORS_ORIGIN")
        .ok()
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<HeaderValue>())
        .transpose()?;
    let addr: SocketAddr = format!(
        "{}:{}",
        env::var("BIND_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned()),
        env::var("PORT").unwrap_or_else(|_| "8080".to_owned())
    )
    .parse()?;
    let owner = env::var("DEVJOURNEY_REPO_OWNER").unwrap_or_else(|_| "upayanmazumder".to_owned());
    let repo = env::var("DEVJOURNEY_REPO_NAME").unwrap_or_else(|_| "DevJourney".to_owned());
    if !devjourney::valid_repo_part(&owner) || !devjourney::valid_repo_part(&repo) {
        return Err("invalid DevJourney repository owner or name".into());
    }
    let devjourney = Arc::new(
        devjourney::DevJourney::new(
            client,
            owner,
            repo,
            env::var("DEVJOURNEY_GITHUB_TOKEN")
                .ok()
                .filter(|token| !token.is_empty()),
            upstream_base("DEVJOURNEY_API_BASE", "https://api.github.com")?,
        )
        .with_store(shared.clone())
        .with_webhook(
            env::var("DEVJOURNEY_WEBHOOK_SECRET")
                .ok()
                .filter(|secret| !secret.is_empty()),
        )?,
    );
    let state = Arc::new(AppState {
        spotify,
        discord,
        github,
        pc,
        devjourney,
        spotify_cache: Cache::new(Duration::from_secs(10)).with_store("spotify", shared.clone()),
        discord_cache: Cache::new(Duration::from_secs(15)).with_store("discord", shared.clone()),
        github_cache: Cache::with_error_ttl(
            Duration::from_secs(6 * 60 * 60),
            Duration::from_secs(60),
        )
        .with_store("github", shared.clone()),
        shared,
    });
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("stats API listening on {}", listener.local_addr()?);
    #[cfg(unix)]
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
    let shutdown = async move {
        #[cfg(unix)]
        tokio::select! {
            _ = terminate.recv() => {},
            _ = tokio::signal::ctrl_c() => {},
        }
        #[cfg(not(unix))]
        let _ = tokio::signal::ctrl_c().await;
    };
    axum::serve(listener, router(state, origin))
        .with_graceful_shutdown(shutdown)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::routing::post;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn upstream_overrides_require_https_off_loopback() {
        let check = |value: &str| check_upstream("X", value.to_owned()).is_ok();
        assert!(check("https://api.lanyard.rest/v1"));
        assert!(check("http://127.0.0.1:9000"));
        assert!(check("http://[::1]:9000"));
        assert!(check("http://localhost:9000/v1"));
        assert!(!check("http://api.lanyard.rest/v1"));
        assert!(!check("http://127.0.0.1.example.com"));
        assert!(!check("ftp://127.0.0.1"));
        assert!(!check("not a url"));
    }

    async fn serve(app: Router) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn combined_stats_keep_partial_data_and_hide_provider_private_fields() {
        let token_calls = Arc::new(AtomicUsize::new(0));
        let calls = token_calls.clone();
        let upstream = Router::new()
            .route("/token", post(move || {
                let calls = calls.clone();
                async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    Json(json!({"access_token":"secret-access","expires_in":3600}))
                }
            }))
            .route("/v1/me/player/currently-playing", get(|| async { StatusCode::NO_CONTENT }))
            .route("/v1/me/player", get(|| async { Json(json!({"shuffle_state":false,"repeat_state":"off"})) }))
            .route("/v1/me/player/recently-played", get(|| async { Json(json!({"items":[]})) }))
            .route("/v1/me/top/{kind}", get(|| async { Json(json!({"items":[]})) }))
            .route("/v1/users/123", get(|| async {
                Json(json!({"success":true,"data":{
                    "discord_status":"online",
                    "discord_user":{"id":"123","username":"tester","avatar":null,"email":"private"},
                    "activities":[{"type":4,"name":"Custom Status","state":"Writing","emoji":{"name":"code"},"session_id":"private"}],
                    "kv":{"secret":"private"},
                    "active_on_discord_web":true
                }}))
            }));
        let base = serve(upstream).await;
        let client = reqwest::Client::new();
        let state = Arc::new(AppState {
            shared: None,
            spotify: Some(spotify::Spotify::new(
                client.clone(),
                "id".into(),
                "secret".into(),
                "refresh".into(),
                format!("{base}/v1"),
                format!("{base}/token"),
            )),
            discord: Some(discord::Discord::new(
                client.clone(),
                "123".into(),
                format!("{base}/v1"),
            )),
            github: None,
            pc: None,
            devjourney: Arc::new(devjourney::DevJourney::new(
                client.clone(),
                "owner".into(),
                "repo".into(),
                None,
                base.clone(),
            )),
            spotify_cache: Cache::new(Duration::from_secs(60)),
            discord_cache: Cache::new(Duration::from_secs(15)),
            github_cache: Cache::new(Duration::from_secs(60)),
        });
        let url = serve(router(state, None)).await;
        let result: Value = client
            .get(format!("{url}/api/stats"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(result["spotify"]["playback"]["isPlaying"], false);
        assert_eq!(result["spotify"]["playback"]["shuffle"], false);
        assert_eq!(result["spotify"]["topArtists"]["short_term"], json!([]));
        assert_eq!(result["discord"]["activities"][0]["state"], "Writing");
        assert_eq!(result["discord"]["activities"][0]["emoji"]["name"], "code");
        assert_eq!(result["discord"]["active_on_discord_web"], true);
        assert!(result["discord"].get("kv").is_none());
        assert!(
            result["discord"]["activities"][0]
                .get("session_id")
                .is_none()
        );
        assert!(result["discord"]["discord_user"].get("email").is_none());
        let second = client
            .get(format!("{url}/api/stats/spotify"))
            .send()
            .await
            .unwrap();
        assert_eq!(second.status(), StatusCode::OK);
        assert_eq!(token_calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn failed_spotify_does_not_erase_discord() {
        let upstream = Router::new()
            .route(
                "/token",
                post(|| async { Json(json!({"access_token":"test","expires_in":3600})) }),
            )
            .route("/v1/me/{*rest}", get(|| async { StatusCode::BAD_GATEWAY }))
            .route(
                "/v1/users/123",
                get(|| async {
                    Json(json!({"success":true,"data":{
                        "discord_status":"offline","discord_user":{"id":"123","username":"tester"}
                    }}))
                }),
            );
        let base = serve(upstream).await;
        let client = reqwest::Client::new();
        let state = Arc::new(AppState {
            shared: None,
            spotify: Some(spotify::Spotify::new(
                client.clone(),
                "id".into(),
                "secret".into(),
                "refresh".into(),
                format!("{base}/v1"),
                format!("{base}/token"),
            )),
            discord: Some(discord::Discord::new(
                client.clone(),
                "123".into(),
                format!("{base}/v1"),
            )),
            github: None,
            pc: None,
            devjourney: Arc::new(devjourney::DevJourney::new(
                client.clone(),
                "owner".into(),
                "repo".into(),
                None,
                base.clone(),
            )),
            spotify_cache: Cache::new(Duration::from_secs(60)),
            discord_cache: Cache::new(Duration::from_secs(15)),
            github_cache: Cache::new(Duration::from_secs(60)),
        });
        let url = serve(router(state, None)).await;
        let response = client.get(format!("{url}/api/stats")).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value = response.json().await.unwrap();
        assert!(body["spotify"].is_null());
        assert_eq!(body["discord"]["discord_status"], "offline");
        assert_eq!(body["errors"]["spotify"], "Spotify endpoints unavailable");
        let spotify_only = client
            .get(format!("{url}/api/stats/spotify"))
            .send()
            .await
            .unwrap();
        assert_eq!(spotify_only.status(), StatusCode::BAD_GATEWAY);
    }

    #[tokio::test]
    async fn spotify_live_refresh_reads_player_each_time_and_top_items_once() {
        let player_calls = Arc::new(AtomicUsize::new(0));
        let top_calls = Arc::new(AtomicUsize::new(0));
        let (player, top) = (player_calls.clone(), top_calls.clone());
        let upstream = Router::new()
            .route(
                "/token",
                post(|| async { Json(json!({"access_token":"test","expires_in":3600})) }),
            )
            .route(
                "/v1/me/player",
                get(move || {
                    let player = player.clone();
                    async move {
                        player.fetch_add(1, Ordering::SeqCst);
                        Json(json!({
                            "is_playing": true,
                            "progress_ms": 61_000,
                            "timestamp": 1,
                            "currently_playing_type": "track",
                            "item": {"name": "Song", "duration_ms": 200_000, "artists": [{"name": "Artist"}]}
                        }))
                    }
                }),
            )
            .route(
                "/v1/me/player/recently-played",
                get(|| async { Json(json!({"items":[]})) }),
            )
            .route(
                "/v1/me/top/{kind}",
                get(move || {
                    let top = top.clone();
                    async move {
                        top.fetch_add(1, Ordering::SeqCst);
                        Json(json!({"items":[{"name":"Ranked"}]}))
                    }
                }),
            );
        let base = serve(upstream).await;
        let client = reqwest::Client::new();
        let state = Arc::new(AppState {
            shared: None,
            spotify: Some(spotify::Spotify::new(
                client.clone(),
                "id".into(),
                "secret".into(),
                "refresh".into(),
                format!("{base}/v1"),
                format!("{base}/token"),
            )),
            discord: None,
            github: None,
            pc: None,
            devjourney: Arc::new(devjourney::DevJourney::new(
                client.clone(),
                "owner".into(),
                "repo".into(),
                None,
                base.clone(),
            )),
            // No response cache, so every request is a live refresh.
            spotify_cache: Cache::new(Duration::ZERO),
            discord_cache: Cache::new(Duration::ZERO),
            github_cache: Cache::new(Duration::ZERO),
        });
        let url = serve(router(state, None)).await;
        let before = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        let mut last = Value::Null;
        for _ in 0..2 {
            last = client
                .get(format!("{url}/api/stats/spotify"))
                .send()
                .await
                .unwrap()
                .json()
                .await
                .unwrap();
        }
        let playback = &last["data"]["playback"];
        assert_eq!(player_calls.load(Ordering::SeqCst), 2);
        assert_eq!(top_calls.load(Ordering::SeqCst), 6);
        assert_eq!(playback["isPlaying"], true);
        assert_eq!(playback["progress"], 61_000);
        assert!(playback["fetchedAt"].as_u64().unwrap() >= before);
        assert_eq!(
            last["data"]["topTracks"]["short_term"][0]["title"],
            "Ranked"
        );
    }
    #[tokio::test]
    async fn pc_report_requires_signature_and_rejects_replay() {
        use hmac::{Hmac, Mac};
        let client = reqwest::Client::new();
        let state = Arc::new(AppState {
            shared: None,
            spotify: None,
            discord: None,
            github: None,
            pc: Some(Arc::new(pc::Pc::new("main".into(), "a".repeat(32)))),
            devjourney: Arc::new(devjourney::DevJourney::new(
                client.clone(),
                "owner".into(),
                "repo".into(),
                None,
                "http://127.0.0.1:1".into(),
            )),
            spotify_cache: Cache::new(Duration::from_secs(60)),
            discord_cache: Cache::new(Duration::from_secs(15)),
            github_cache: Cache::new(Duration::from_secs(60)),
        });
        let url = serve(router(state, None)).await;
        let body = json!({"cpu_percent":25.0,"memory_used_bytes":20,"memory_total_bytes":100,
            "disk_used_bytes":30,"disk_total_bytes":100,"uptime_seconds":200,
            "zed":{"workspace":"upayan.dev","file":"main.rs","active_seconds":60,"last_active_at":1000,"is_active":true,"repo":"upayanmazumder/upayan.dev"}})
        .to_string();
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .to_string();
        let mut mac = Hmac::<sha2::Sha256>::new_from_slice("a".repeat(32).as_bytes()).unwrap();
        mac.update(format!("{stamp}\nmain\n{body}").as_bytes());
        let signature = hex::encode(mac.finalize().into_bytes());
        let send = |signature: &str| {
            client
                .post(format!("{url}/api/pc/report"))
                .header("X-PC-ID", "main")
                .header("X-Timestamp", stamp.as_str())
                .header("X-Signature", signature)
                .body(body.clone())
        };
        assert_eq!(
            send("wrong").send().await.unwrap().status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            send(&signature).send().await.unwrap().status(),
            StatusCode::ACCEPTED
        );
        assert_eq!(
            send(&signature).send().await.unwrap().status(),
            StatusCode::UNAUTHORIZED
        );
        let stats: Value = client
            .get(format!("{url}/api/stats"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(stats["pc"]["online"], true);
        assert_eq!(stats["pc"]["stats"]["cpu_percent"], 25.0);
        assert_eq!(stats["pc"]["stats"]["zed"]["workspace"], "upayan.dev");
        assert_eq!(stats["pc"]["stats"]["zed"]["file"], "main.rs");
        assert_eq!(stats["pc"]["stats"]["zed"]["active_seconds"], 60);
        assert_eq!(stats["pc"]["stats"]["zed"]["last_active_at"], 1000);
        assert_eq!(stats["pc"]["stats"]["zed"]["is_active"], true);
        assert_eq!(
            stats["pc"]["stats"]["zed"]["repo"],
            "upayanmazumder/upayan.dev"
        );
        let pc: Value = client
            .get(format!("{url}/api/stats/pc"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(pc["stats"]["memory_used_bytes"], 20);
    }

    #[tokio::test]
    async fn devjourney_preserves_github_contents_and_rejects_traversal() {
        let upstream = Router::new()
            .route(
                "/repos/owner/repo/contents",
                get(|| async {
                    Json(json!([{"name":"notes","path":"notes","type":"dir","sha":"abc"}]))
                }),
            )
            .route(
                "/repos/owner/repo/contents/{*path}",
                get(|uri: axum::http::Uri| async move {
                    Json(
                        json!({"name":"hello world.md","path":"notes/hello world.md",
                    "type":"file","encoding":"base64","content":"aGVsbG8=",
                    "requestPath":uri.path()}),
                    )
                }),
            );
        let base = serve(upstream).await;
        let client = reqwest::Client::new();
        let state = Arc::new(AppState {
            shared: None,
            spotify: None,
            discord: None,
            github: None,
            pc: None,
            devjourney: Arc::new(devjourney::DevJourney::new(
                client.clone(),
                "owner".into(),
                "repo".into(),
                None,
                base,
            )),
            spotify_cache: Cache::new(Duration::from_secs(60)),
            discord_cache: Cache::new(Duration::from_secs(15)),
            github_cache: Cache::new(Duration::from_secs(60)),
        });
        let url = serve(router(state, None)).await;
        let root: Value = client
            .get(format!("{url}/devjourney"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(root[0]["path"], "notes");
        let file: Value = client
            .get(format!("{url}/devjourney"))
            .query(&[("path", "notes/hello world.md")])
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(file["content"], "aGVsbG8=");
        assert!(
            file["requestPath"]
                .as_str()
                .unwrap()
                .contains("hello%20world")
        );
        let bad = client
            .get(format!("{url}/devjourney"))
            .query(&[("path", "../private")])
            .send()
            .await
            .unwrap();
        assert_eq!(bad.status(), StatusCode::BAD_REQUEST);
    }

    fn github_state(github: Option<github::GitHub>) -> Shared {
        Arc::new(AppState {
            shared: None,
            spotify: None,
            discord: None,
            github,
            pc: None,
            devjourney: Arc::new(devjourney::DevJourney::new(
                reqwest::Client::new(),
                "owner".into(),
                "repo".into(),
                None,
                "http://127.0.0.1:1".into(),
            )),
            spotify_cache: Cache::new(Duration::from_secs(60)),
            discord_cache: Cache::new(Duration::from_secs(15)),
            github_cache: Cache::with_error_ttl(
                Duration::from_secs(6 * 60 * 60),
                Duration::from_secs(60),
            ),
        })
    }

    /// Serves `/graphql` with a fixed status and body and counts the calls.
    async fn github_upstream(status: StatusCode, body: Value) -> (String, Arc<AtomicUsize>) {
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let upstream = Router::new().route(
            "/graphql",
            post(
                move |headers: axum::http::HeaderMap, Json(request): Json<Value>| {
                    let counter = counter.clone();
                    let body = body.clone();
                    async move {
                        counter.fetch_add(1, Ordering::SeqCst);
                        let authorized = headers.get(header::AUTHORIZATION)
                            == Some(&HeaderValue::from_static("bearer test-token"))
                            && headers.contains_key(header::USER_AGENT)
                            && request["variables"]["login"] == "octo"
                            && request["query"]
                                .as_str()
                                .is_some_and(|query| query.contains("contributionCalendar"));
                        if authorized {
                            (status, Json(body))
                        } else {
                            (
                                StatusCode::UNAUTHORIZED,
                                Json(json!({"message":"bad request"})),
                            )
                        }
                    }
                },
            ),
        );
        (serve(upstream).await, calls)
    }

    async fn github_service(status: StatusCode, body: Value) -> (String, Arc<AtomicUsize>) {
        let (base, calls) = github_upstream(status, body).await;
        let provider = github::GitHub::new(
            reqwest::Client::new(),
            "octo".into(),
            "test-token".into(),
            format!("{base}/"),
        );
        (
            serve(router(github_state(Some(provider)), None)).await,
            calls,
        )
    }

    fn day(date: &str, count: u64, level: &str) -> Value {
        json!({"date":date,"contributionCount":count,"contributionLevel":level,
            "repository":{"name":"secret-repo"}})
    }

    fn calendar(total: u64, weeks: Vec<Vec<Value>>) -> Value {
        let weeks: Vec<Value> = weeks
            .into_iter()
            .map(|days| json!({"contributionDays":days}))
            .collect();
        json!({"data":{"user":{"contributionsCollection":{"contributionCalendar":{
            "totalContributions":total,"weeks":weeks
        }}}}})
    }

    #[tokio::test]
    async fn github_contributions_map_levels_totals_and_order() {
        let upstream = calendar(
            21,
            vec![
                vec![
                    day("2026-10-11", 9, "FOURTH_QUARTILE"),
                    day("2026-10-12", 0, "NONE"),
                ],
                vec![
                    day("2025-10-12", 1, "FIRST_QUARTILE"),
                    day("2025-10-13", 3, "SECOND_QUARTILE"),
                ],
                vec![
                    day("2025-10-25", 8, "THIRD_QUARTILE"),
                    day("2025-10-19", 0, "NONE"),
                ],
            ],
        );
        let (url, _) = github_service(StatusCode::OK, upstream).await;
        let response = reqwest::get(format!("{url}/api/github/contributions"))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let text = response.text().await.unwrap();
        assert!(!text.contains("secret-repo"));
        assert!(!text.contains("test-token"));
        let mut body: Value = serde_json::from_str(&text).unwrap();
        let fetched_at = body["fetched_at"].take();
        let fetched_at = fetched_at.as_str().unwrap();
        assert_eq!(fetched_at.len(), 20);
        assert!(fetched_at.ends_with('Z') && fetched_at.as_bytes()[10] == b'T');
        assert_eq!(
            body,
            json!({
                "user": "octo",
                "total": 21,
                "weeks": [
                    {"days": [
                        {"date": "2025-10-12", "count": 1, "level": 1},
                        {"date": "2025-10-13", "count": 3, "level": 2}
                    ]},
                    {"days": [
                        {"date": "2025-10-19", "count": 0, "level": 0},
                        {"date": "2025-10-25", "count": 8, "level": 3}
                    ]},
                    {"days": [
                        {"date": "2026-10-11", "count": 9, "level": 4},
                        {"date": "2026-10-12", "count": 0, "level": 0}
                    ]}
                ],
                "fetched_at": null
            })
        );
    }

    #[tokio::test]
    async fn github_contributions_are_cached_and_single_flight() {
        let upstream = calendar(1, vec![vec![day("2026-10-13", 1, "FIRST_QUARTILE")]]);
        let (url, calls) = github_service(StatusCode::OK, upstream).await;
        let route = format!("{url}/api/github/contributions");
        let (a, b, c) = tokio::join!(
            reqwest::get(&route),
            reqwest::get(&route),
            reqwest::get(&route)
        );
        let mut fetched = Vec::new();
        for response in [a, b, c] {
            let response = response.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body: Value = response.json().await.unwrap();
            assert_eq!(body["total"], 1);
            fetched.push(body["fetched_at"].clone());
        }
        let later: Value = reqwest::get(&route).await.unwrap().json().await.unwrap();
        fetched.push(later["fetched_at"].clone());
        assert!(fetched.iter().all(|at| *at == fetched[0]));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn github_contributions_without_token_return_503() {
        let url = serve(router(github_state(None), None)).await;
        let response = reqwest::get(format!("{url}/api/github/contributions"))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body: Value = response.json().await.unwrap();
        assert_eq!(body, json!({"error":"github contributions not configured"}));
    }

    #[tokio::test]
    async fn github_upstream_failure_returns_502_without_upstream_body() {
        let (url, calls) = github_service(
            StatusCode::INTERNAL_SERVER_ERROR,
            json!({"message":"upstream-secret-detail"}),
        )
        .await;
        let route = format!("{url}/api/github/contributions");
        for _ in 0..2 {
            let response = reqwest::get(&route).await.unwrap();
            assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
            let body: Value = response.json().await.unwrap();
            assert_eq!(body, json!({"error":"GitHub returned an error"}));
        }
        // Failures are cached briefly so a GitHub outage is not hammered.
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn github_graphql_errors_return_502() {
        let (url, _) = github_service(
            StatusCode::OK,
            json!({"data":{"user":null},"errors":[{"message":"Could not resolve upstream-secret-detail"}]}),
        )
        .await;
        let response = reqwest::get(format!("{url}/api/github/contributions"))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
        let body: Value = response.json().await.unwrap();
        assert_eq!(body, json!({"error":"GitHub query failed"}));
    }

    #[tokio::test]
    async fn devjourney_webhook_refreshes_contents_through_the_public_router() {
        use hmac::{Hmac, Mac};

        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let upstream = serve(Router::new().route(
            "/repos/owner/repo/contents",
            get(move || {
                let revision = count.fetch_add(1, Ordering::SeqCst);
                async move { Json(json!({"revision": revision})) }
            }),
        ))
        .await;
        let client = reqwest::Client::new();
        let secret = "a".repeat(32);
        let state = Arc::new(AppState {
            spotify: None,
            discord: None,
            github: None,
            pc: None,
            devjourney: Arc::new(
                devjourney::DevJourney::new(
                    client.clone(),
                    "owner".into(),
                    "repo".into(),
                    None,
                    upstream,
                )
                .with_webhook(Some(secret.clone()))
                .unwrap(),
            ),
            spotify_cache: Cache::new(Duration::from_secs(10)),
            discord_cache: Cache::new(Duration::from_secs(15)),
            github_cache: Cache::new(Duration::from_secs(3600)),
            shared: None,
        });
        let url = serve(router(state, None)).await;
        for _ in 0..2 {
            let cached: Value = client
                .get(format!("{url}/devjourney"))
                .send()
                .await
                .unwrap()
                .json()
                .await
                .unwrap();
            assert_eq!(cached["revision"], 0);
        }
        let body = json!({
            "ref": "refs/heads/main",
            "deleted": false,
            "repository": {"full_name": "owner/repo", "default_branch": "main"}
        })
        .to_string();
        let mut mac = Hmac::<sha2::Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(body.as_bytes());
        let signature = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
        let response = client
            .post(format!("{url}/devjourney/webhook"))
            .header("x-github-event", "push")
            .header("x-hub-signature-256", signature)
            .body(body)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        let fresh: Value = client
            .get(format!("{url}/devjourney"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(fresh["revision"], 1);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        let oversized = client
            .post(format!("{url}/devjourney/webhook"))
            .body(vec![b' '; devjourney::webhook::MAX_BODY_BYTES + 1])
            .send()
            .await
            .unwrap();
        assert_eq!(oversized.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }
}
