use super::*;
use axum::{Router, routing::get};
use std::sync::atomic::{AtomicUsize, Ordering};

mod shared;

async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}")
}

async fn service(upstream: Router, token: Option<String>) -> (String, Arc<DevJourney>) {
    let base = serve(upstream).await;
    let state = Arc::new(DevJourney::new(
        reqwest::Client::new(),
        "owner".into(),
        "repo".into(),
        token,
        base,
    ));
    let url = serve(
        Router::new()
            .route("/devjourney", get(proxy))
            .with_state(state.clone()),
    )
    .await;
    (url, state)
}

#[tokio::test]
async fn repeated_and_concurrent_root_reads_share_one_github_request() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let (url, _) = service(
        Router::new().route(
            "/repos/owner/repo/contents",
            get(move || {
                let count = count.clone();
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    Json(json!([{"name":"notes", "type":"dir"}]))
                }
            }),
        ),
        None,
    )
    .await;
    let client = reqwest::Client::new();
    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..8 {
        let client = client.clone();
        let path = format!("{url}/devjourney");
        tasks.spawn(async move {
            let response = client.get(path).send().await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.json::<Value>().await.unwrap()[0]["name"], "notes");
        });
    }
    while let Some(result) = tasks.join_next().await {
        result.unwrap();
    }
    let response = client
        .get(format!("{url}/devjourney?path="))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn distinct_paths_cannot_bypass_the_anonymous_hourly_budget() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let (url, _) = service(
        Router::new().route(
            "/repos/owner/repo/contents/{*path}",
            get(move || {
                let count = count.clone();
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    Json(json!({"type":"file", "content":"aGVsbG8="}))
                }
            }),
        ),
        None,
    )
    .await;
    let client = reqwest::Client::new();
    for i in 0..30 {
        assert_eq!(
            client
                .get(format!("{url}/devjourney?path=file{i}"))
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
    }
    let response = client
        .get(format!("{url}/devjourney?path=another"))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(
        response.headers()["retry-after"]
            .to_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
            > 0
    );
    assert_eq!(calls.load(Ordering::SeqCst), 30);
    // Cached contents remain available even when the upstream budget is spent.
    assert_eq!(
        client
            .get(format!("{url}/devjourney?path=file0"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    assert_eq!(calls.load(Ordering::SeqCst), 30);
}

#[tokio::test]
async fn throttling_one_path_stops_uncached_reads_for_other_paths() {
    for status in [StatusCode::FORBIDDEN, StatusCode::TOO_MANY_REQUESTS] {
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let (url, _) = service(
            Router::new().route(
                "/repos/owner/repo/contents/{*path}",
                get(move || {
                    let count = count.clone();
                    async move {
                        count.fetch_add(1, Ordering::SeqCst);
                        (status, [("retry-after", "120")], "private upstream error")
                    }
                }),
            ),
            None,
        )
        .await;
        let client = reqwest::Client::new();
        let first = client
            .get(format!("{url}/devjourney?path=first"))
            .send()
            .await
            .unwrap();
        assert_eq!(first.status(), status);
        assert_eq!(first.headers()["retry-after"], "120");
        assert!(
            !first
                .text()
                .await
                .unwrap()
                .contains("private upstream error")
        );
        let second = client
            .get(format!("{url}/devjourney?path=second"))
            .send()
            .await
            .unwrap();
        assert_eq!(second.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert!(
            second.headers()["retry-after"]
                .to_str()
                .unwrap()
                .parse::<u64>()
                .unwrap()
                >= 119
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn missing_paths_are_cached_too() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let (url, _) = service(
        Router::new().route(
            "/repos/owner/repo/contents/{*path}",
            get(move || {
                let count = count.clone();
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    StatusCode::NOT_FOUND
                }
            }),
        ),
        None,
    )
    .await;
    let client = reqwest::Client::new();
    for _ in 0..3 {
        assert_eq!(
            client
                .get(format!("{url}/devjourney?path=missing"))
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::NOT_FOUND
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn cached_reads_survive_throttling_and_expired_cooldown_recovers() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let (url, state) = service(
        Router::new().route(
            "/repos/owner/repo/contents/{*path}",
            get(move || {
                let count = count.clone();
                async move {
                    let call = count.fetch_add(1, Ordering::SeqCst);
                    if call == 1 {
                        (StatusCode::FORBIDDEN, Json(json!({"error":"upstream"})))
                    } else {
                        (StatusCode::OK, Json(json!({"content":"aGVsbG8="})))
                    }
                }
            }),
        ),
        None,
    )
    .await;
    let client = reqwest::Client::new();
    assert_eq!(
        client
            .get(format!("{url}/devjourney?path=cached"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    let failed = client
        .get(format!("{url}/devjourney?path=limited"))
        .send()
        .await
        .unwrap();
    assert_eq!(failed.status(), StatusCode::FORBIDDEN);
    // No throttling headers: GitHub's documented minimum cooldown is one minute.
    assert_eq!(failed.headers()["retry-after"], "60");
    assert_eq!(
        client
            .get(format!("{url}/devjourney?path=cached"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    assert_eq!(
        client
            .get(format!("{url}/devjourney?path=new"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    // Advance only the stored monotonic deadline, without sleeping or changing global time.
    state.state.lock().await.cooldown = Some((
        Instant::now() - Duration::from_secs(61),
        Duration::from_secs(60),
    ));
    assert_eq!(
        client
            .get(format!("{url}/devjourney?path=new"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn successful_last_quota_response_blocks_further_misses_until_reset() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let reset = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 180;
    let (url, _) = service(
        Router::new().route(
            "/repos/owner/repo/contents/{*path}",
            get(move || {
                let count = count.clone();
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    (
                        [
                            ("x-ratelimit-remaining", "0".to_owned()),
                            ("x-ratelimit-reset", reset.to_string()),
                        ],
                        Json(json!({"content":"aGVsbG8="})),
                    )
                }
            }),
        ),
        Some("dedicated-test-token".into()),
    )
    .await;
    let client = reqwest::Client::new();
    let cached_url = format!("{url}/devjourney?path=last-allowed");
    assert_eq!(
        client.get(&cached_url).send().await.unwrap().status(),
        StatusCode::OK
    );
    let limited = client
        .get(format!("{url}/devjourney?path=another"))
        .send()
        .await
        .unwrap();
    assert_eq!(limited.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert!(
        limited.headers()["retry-after"]
            .to_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
            >= 179
    );
    assert_eq!(
        client.get(cached_url).send().await.unwrap().status(),
        StatusCode::OK
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn cache_expiry_refetches_and_the_rolling_budget_recovers() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let (url, state) = service(
        Router::new().route(
            "/repos/owner/repo/contents",
            get(move || {
                let count = count.clone();
                async move {
                    let revision = count.fetch_add(1, Ordering::SeqCst);
                    Json(json!({"revision":revision}))
                }
            }),
        ),
        None,
    )
    .await;
    let client = reqwest::Client::new();
    let root = format!("{url}/devjourney");
    assert_eq!(
        client
            .get(&root)
            .send()
            .await
            .unwrap()
            .json::<Value>()
            .await
            .unwrap()["revision"],
        0
    );
    {
        let mut guard = state.state.lock().await;
        guard.cache.get_mut("").unwrap().at = Instant::now() - CACHE_TTL;
        // An old, fully spent budget must not block a new request after its rolling window.
        guard.calls = VecDeque::from(vec![Instant::now() - BUDGET_WINDOW; 30]);
    }
    assert_eq!(
        client
            .get(&root)
            .send()
            .await
            .unwrap()
            .json::<Value>()
            .await
            .unwrap()["revision"],
        1
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn invalid_upstream_json_cools_down_distinct_paths() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let (url, _) = service(
        Router::new().route(
            "/repos/owner/repo/contents/{*path}",
            get(move || {
                let count = count.clone();
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    "not json"
                }
            }),
        ),
        None,
    )
    .await;
    let client = reqwest::Client::new();
    assert_eq!(
        client
            .get(format!("{url}/devjourney?path=bad"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::BAD_GATEWAY
    );
    assert_eq!(
        client
            .get(format!("{url}/devjourney?path=another"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn full_fetch_queue_rejects_misses_but_not_cached_contents() {
    let (url, state) = service(
        Router::new().route(
            "/repos/owner/repo/contents",
            get(|| async { Json(json!([])) }),
        ),
        None,
    )
    .await;
    let client = reqwest::Client::new();
    assert_eq!(
        client
            .get(format!("{url}/devjourney"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    let _held = state
        .pending
        .acquire_many(MAX_PENDING as u32)
        .await
        .unwrap();
    let busy = client
        .get(format!("{url}/devjourney?path=new"))
        .send()
        .await
        .unwrap();
    assert_eq!(busy.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(busy.headers()["retry-after"], "1");
    assert_eq!(
        client
            .get(format!("{url}/devjourney"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
}

#[test]
fn cache_bounds_evict_oldest_entries_by_count_and_body_size() {
    let mut state = ProxyState::default();
    for i in 0..MAX_ENTRIES + 1 {
        state.insert(
            i.to_string(),
            ProxyReply {
                status: StatusCode::OK,
                body: Bytes::from_static(b"[]"),
                retry_after: None,
            },
        );
        // Deterministic eviction order, even if the platform's clock has coarse resolution.
        state.cache.get_mut(&i.to_string()).unwrap().at =
            Instant::now() - Duration::from_secs((MAX_ENTRIES - i) as u64);
    }
    assert!(!state.cache.contains_key("0"));
    assert_eq!(state.cache.len(), MAX_ENTRIES);
    let large = Bytes::from(vec![b' '; MAX_RESPONSE_BYTES]);
    for i in 0..5 {
        state.insert(
            format!("large{i}"),
            ProxyReply {
                status: StatusCode::OK,
                body: large.clone(),
                retry_after: None,
            },
        );
    }
    assert!(!state.cache.contains_key("large0"));
    assert!(state.cache.contains_key("large4"));
    assert!(state.cache_bytes <= MAX_CACHE_BYTES);
}

#[tokio::test]
async fn token_budget_survives_cache_eviction_and_still_serves_cached_files() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let (url, _) = service(
        Router::new().route(
            "/repos/owner/repo/contents/{*path}",
            get(move || {
                let count = count.clone();
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    Json(json!({"type":"file", "content":"aGVsbG8="}))
                }
            }),
        ),
        Some("dedicated-test-token".into()),
    )
    .await;
    let client = reqwest::Client::new();
    for i in 0..300 {
        assert_eq!(
            client
                .get(format!("{url}/devjourney?path=file{i}"))
                .send()
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
    }
    // file0 was evicted, but eviction must not refund the budget spent fetching it.
    assert_eq!(
        client
            .get(format!("{url}/devjourney?path=file0"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(
        client
            .get(format!("{url}/devjourney?path=file299"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    assert_eq!(calls.load(Ordering::SeqCst), 300);
}
