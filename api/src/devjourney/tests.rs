use super::*;
use axum::{Router, routing::get};
use std::sync::atomic::{AtomicUsize, Ordering};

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
