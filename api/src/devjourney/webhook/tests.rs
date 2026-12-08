use super::{Config, MAX_BODY_BYTES, receive};
use crate::devjourney::{DevJourney, proxy};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
};
use hmac::{Hmac, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tokio::sync::Notify;

const SECRET: &str = "0123456789abcdef0123456789abcdef";

async fn serve(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}")
}

/// Serves the proxy and the webhook exactly as `main` composes them, body limit included.
async fn service(upstream: Router, secret: Option<&str>) -> String {
    let base = serve(upstream).await;
    let state = Arc::new(
        DevJourney::new(
            reqwest::Client::new(),
            "owner".to_owned(),
            "repo".to_owned(),
            None,
            base,
        )
        .with_webhook(secret.map(str::to_owned))
        .unwrap(),
    );
    serve(
        Router::new()
            .route("/devjourney", get(proxy))
            .route("/devjourney/webhook", post(receive))
            .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
            .with_state(state),
    )
    .await
}

fn sign(secret: &str, body: &[u8]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(body);
    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}

async fn post_webhook(
    client: &reqwest::Client,
    url: &str,
    event: Option<&str>,
    signature: Option<&str>,
    body: &[u8],
) -> reqwest::Response {
    let mut request = client
        .post(format!("{url}/devjourney/webhook"))
        .body(body.to_vec());
    if let Some(event) = event {
        request = request.header("x-github-event", event);
    }
    if let Some(signature) = signature {
        request = request.header("x-hub-signature-256", signature);
    }
    request.send().await.unwrap()
}

async fn signed_push(client: &reqwest::Client, url: &str, body: &[u8]) -> reqwest::Response {
    post_webhook(client, url, Some("push"), Some(&sign(SECRET, body)), body).await
}

fn push_body(full_name: &str, default_branch: &str, reference: &str, deleted: bool) -> Vec<u8> {
    serde_json::to_vec(&json!({
        "ref": reference,
        "deleted": deleted,
        "repository": {
            "full_name": full_name,
            "default_branch": default_branch,
        },
    }))
    .unwrap()
}

fn matching_push() -> Vec<u8> {
    push_body("owner/repo", "main", "refs/heads/main", false)
}

async fn status_of(client: &reqwest::Client, url: &str) -> StatusCode {
    client.get(url).send().await.unwrap().status()
}

fn assert_no_store(response: &reqwest::Response) {
    assert_eq!(response.headers()["cache-control"], "no-store");
}

/// Root listing, one existing file and one missing path, each counted separately so a test can
/// tell a cached answer from a refetch.
fn contents_upstream() -> (Router, Arc<AtomicUsize>, Arc<AtomicUsize>, Arc<AtomicUsize>) {
    let root = Arc::new(AtomicUsize::new(0));
    let file = Arc::new(AtomicUsize::new(0));
    let missing = Arc::new(AtomicUsize::new(0));
    let root_calls = root.clone();
    let file_calls = file.clone();
    let missing_calls = missing.clone();
    let app = Router::new()
        .route(
            "/repos/owner/repo/contents",
            get(move || {
                let calls = root_calls.clone();
                async move {
                    let revision = calls.fetch_add(1, Ordering::SeqCst);
                    Json(json!({"revision": revision}))
                }
            }),
        )
        .route(
            "/repos/owner/repo/contents/{*path}",
            get(move |Path(path): Path<String>| {
                let file_calls = file_calls.clone();
                let missing_calls = missing_calls.clone();
                async move {
                    if path == "file.txt" {
                        let revision = file_calls.fetch_add(1, Ordering::SeqCst);
                        return Json(json!({"type": "file", "revision": revision})).into_response();
                    }
                    missing_calls.fetch_add(1, Ordering::SeqCst);
                    StatusCode::NOT_FOUND.into_response()
                }
            }),
        );
    (app, root, file, missing)
}

#[tokio::test]
async fn signed_push_invalidates_positive_and_negative_cache_entries() {
    let (upstream, root, file, missing) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    let file_url = format!("{url}/devjourney?path=file.txt");
    let missing_url = format!("{url}/devjourney?path=missing.txt");

    let first = client.get(&root_url).send().await.unwrap();
    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(first.json::<Value>().await.unwrap()["revision"], 0);
    assert_eq!(root.load(Ordering::SeqCst), 1);

    let first_file = client.get(&file_url).send().await.unwrap();
    assert_eq!(first_file.status(), StatusCode::OK);
    assert_eq!(first_file.json::<Value>().await.unwrap()["revision"], 0);
    assert_eq!(file.load(Ordering::SeqCst), 1);

    assert_eq!(
        status_of(&client, &missing_url).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(missing.load(Ordering::SeqCst), 1);

    // Both the successes and the cached failure answer without another upstream call.
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(status_of(&client, &file_url).await, StatusCode::OK);
    assert_eq!(
        status_of(&client, &missing_url).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(root.load(Ordering::SeqCst), 1);
    assert_eq!(file.load(Ordering::SeqCst), 1);
    assert_eq!(missing.load(Ordering::SeqCst), 1);

    let body = matching_push();
    let response = signed_push(&client, &url, &body).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_no_store(&response);

    let refreshed = client.get(&root_url).send().await.unwrap();
    assert_eq!(refreshed.status(), StatusCode::OK);
    assert_eq!(refreshed.json::<Value>().await.unwrap()["revision"], 1);
    assert_eq!(root.load(Ordering::SeqCst), 2);

    assert_eq!(status_of(&client, &file_url).await, StatusCode::OK);
    assert_eq!(file.load(Ordering::SeqCst), 2);
    // The negative entry was cleared too, so the missing path is fetched again.
    assert_eq!(
        status_of(&client, &missing_url).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(missing.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn non_default_branch_and_tag_pushes_are_ignored() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);

    for reference in ["refs/heads/feature", "refs/tags/v1", "refs/heads/main-old"] {
        let body = push_body("owner/repo", "main", reference, false);
        let response = signed_push(&client, &url, &body).await;
        assert_eq!(response.status(), StatusCode::ACCEPTED);
        assert_no_store(&response);
    }

    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(root.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn deleted_default_branch_push_is_ignored() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);

    let body = push_body("owner/repo", "main", "refs/heads/main", true);
    let response = signed_push(&client, &url, &body).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    assert_no_store(&response);

    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(root.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn ping_is_acknowledged_without_invalidating() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);

    let body = serde_json::to_vec(&json!({
        "zen": "Keep it logically awesome.",
        "hook_id": 1,
        "repository": {"full_name": "owner/repo", "default_branch": "main"},
    }))
    .unwrap();
    let response = post_webhook(
        &client,
        &url,
        Some("ping"),
        Some(&sign(SECRET, &body)),
        &body,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_no_store(&response);

    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(root.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn unsupported_and_missing_events_are_ignored() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);

    let body = matching_push();
    for event in [Some("issues"), Some("pull_request"), None] {
        let response = post_webhook(&client, &url, event, Some(&sign(SECRET, &body)), &body).await;
        assert_eq!(response.status(), StatusCode::ACCEPTED);
        assert_no_store(&response);
    }

    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(root.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_push_for_another_repository_is_forbidden() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);

    let body = push_body("elsewhere/repo", "main", "refs/heads/main", false);
    let response = signed_push(&client, &url, &body).await;
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
    assert_no_store(&response);

    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(root.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn repository_matching_ignores_ascii_case() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);

    let body = push_body("Owner/Repo", "main", "refs/heads/main", false);
    let response = signed_push(&client, &url, &body).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(root.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn push_payloads_require_a_branch_and_a_reference() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);

    for payload in [
        json!({"repository": {"full_name": "owner/repo", "default_branch": "main"}}),
        json!({"ref": "", "repository": {"full_name": "owner/repo", "default_branch": "main"}}),
        json!({"ref": "refs/heads/main", "repository": {"full_name": "owner/repo"}}),
        json!({"ref": "refs/heads/main",
            "repository": {"full_name": "owner/repo", "default_branch": ""}}),
    ] {
        let body = serde_json::to_vec(&payload).unwrap();
        let response = signed_push(&client, &url, &body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_no_store(&response);
    }

    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(root.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn signature_verification_rejects_missing_malformed_and_tampered_digests() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);

    let body = matching_push();
    let response = post_webhook(&client, &url, Some("push"), None, &body).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_no_store(&response);

    for signature in [
        "deadbeef".to_owned(),
        "sha256=deadbeef".to_owned(),
        format!("sha256={}", "g".repeat(64)),
        format!("sha256={}", "0".repeat(64)),
    ] {
        let response = post_webhook(&client, &url, Some("push"), Some(&signature), &body).await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
        assert_no_store(&response);
    }

    // A signature for the untampered body does not authenticate a modified one.
    let signature = sign(SECRET, &body);
    let mut tampered = body.clone();
    tampered.push(b' ');
    let response = post_webhook(&client, &url, Some("push"), Some(&signature), &tampered).await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    assert_no_store(&response);

    // Authenticating the raw bytes comes first, so malformed JSON is only a bad request.
    let malformed = br#"{"ref":"refs/heads/main","repository":"#.to_vec();
    let response = post_webhook(
        &client,
        &url,
        Some("push"),
        Some(&sign(SECRET, &malformed)),
        &malformed,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_no_store(&response);

    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(root.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn unconfigured_webhook_answers_service_unavailable() {
    let (upstream, _, _, _) = contents_upstream();
    let url = service(upstream, None).await;
    let client = reqwest::Client::new();
    let body = matching_push();
    let response = post_webhook(
        &client,
        &url,
        Some("push"),
        Some(&sign(SECRET, &body)),
        &body,
    )
    .await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_no_store(&response);
}

#[test]
fn webhook_secrets_must_be_at_least_32_bytes() {
    assert!(Config::new(String::new()).is_err());
    assert!(Config::new("a".repeat(31)).is_err());
    assert!(Config::new("a".repeat(32)).is_ok());
    assert!(Config::new("a".repeat(33)).is_ok());
}

#[test]
fn building_a_webhook_with_a_weak_secret_fails() {
    let result = DevJourney::new(
        reqwest::Client::new(),
        "owner".to_owned(),
        "repo".to_owned(),
        None,
        "http://127.0.0.1:1".to_owned(),
    )
    .with_webhook(Some("too-short".to_owned()));
    assert!(result.is_err());
}

#[tokio::test]
async fn oversized_bodies_are_rejected_before_authentication() {
    let (upstream, _, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();

    let oversized = vec![b' '; MAX_BODY_BYTES + 1];
    let response = post_webhook(&client, &url, Some("push"), None, &oversized).await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);

    // Exactly at the limit the body reaches the handler, where the JSON is rejected.
    let boundary = vec![b' '; MAX_BODY_BYTES];
    let response = post_webhook(
        &client,
        &url,
        Some("push"),
        Some(&sign(SECRET, &boundary)),
        &boundary,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_replayed_delivery_keeps_the_cache_refreshed_by_the_first() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    let first = client.get(&root_url).send().await.unwrap();
    assert_eq!(first.json::<Value>().await.unwrap()["revision"], 0);
    assert_eq!(root.load(Ordering::SeqCst), 1);

    let body = matching_push();
    let signature = sign(SECRET, &body);
    let response = post_webhook(&client, &url, Some("push"), Some(&signature), &body).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let refreshed = client.get(&root_url).send().await.unwrap();
    assert_eq!(refreshed.json::<Value>().await.unwrap()["revision"], 1);
    assert_eq!(root.load(Ordering::SeqCst), 2);

    // The identical delivery is a replay: acknowledged, but the refreshed cache is untouched.
    let replay = post_webhook(&client, &url, Some("push"), Some(&signature), &body).await;
    assert_eq!(replay.status(), StatusCode::NO_CONTENT);
    assert_no_store(&replay);
    let still_refreshed = client.get(&root_url).send().await.unwrap();
    assert_eq!(
        still_refreshed.json::<Value>().await.unwrap()["revision"],
        1
    );
    assert_eq!(root.load(Ordering::SeqCst), 2);

    // A different body is a new delivery even though it invalidates the same branch.
    let other = serde_json::to_vec(&json!({
        "ref": "refs/heads/main",
        "after": "0123456789abcdef",
        "repository": {"full_name": "owner/repo", "default_branch": "main"},
    }))
    .unwrap();
    let response = signed_push(&client, &url, &other).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    let third = client.get(&root_url).send().await.unwrap();
    assert_eq!(third.json::<Value>().await.unwrap()["revision"], 2);
    assert_eq!(root.load(Ordering::SeqCst), 3);
}

#[derive(Clone)]
struct Gate {
    started: Arc<Notify>,
    release: Arc<Notify>,
    calls: Arc<AtomicUsize>,
}

/// The first fetch reports that it is in flight and then waits, so the test can invalidate the
/// cache while that read is still outstanding without sleeping.
async fn blocked_contents(State(gate): State<Gate>) -> Json<Value> {
    let call = gate.calls.fetch_add(1, Ordering::SeqCst);
    if call == 0 {
        gate.started.notify_one();
        gate.release.notified().await;
    }
    Json(json!({"revision": call}))
}

#[tokio::test]
async fn an_in_flight_read_cannot_refill_an_invalidated_cache() {
    let gate = Gate {
        started: Arc::new(Notify::new()),
        release: Arc::new(Notify::new()),
        calls: Arc::new(AtomicUsize::new(0)),
    };
    let upstream = Router::new()
        .route("/repos/owner/repo/contents", get(blocked_contents))
        .with_state(gate.clone());
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");

    let read = {
        let client = client.clone();
        let root_url = root_url.clone();
        tokio::spawn(async move {
            client
                .get(&root_url)
                .send()
                .await
                .unwrap()
                .json::<Value>()
                .await
                .unwrap()
        })
    };
    gate.started.notified().await;

    let body = matching_push();
    let response = signed_push(&client, &url, &body).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    gate.release.notify_one();
    // The stale read may still answer with the reply it fetched.
    assert_eq!(read.await.unwrap()["revision"], 0);
    assert_eq!(gate.calls.load(Ordering::SeqCst), 1);

    // But it must not have re-seeded the cache: the next read goes upstream again.
    let refreshed = client.get(&root_url).send().await.unwrap();
    assert_eq!(refreshed.status(), StatusCode::OK);
    assert_eq!(refreshed.json::<Value>().await.unwrap()["revision"], 1);
    assert_eq!(gate.calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn invalidation_preserves_the_hourly_budget() {
    let calls = Arc::new(AtomicUsize::new(0));
    let root_calls = calls.clone();
    let path_calls = calls.clone();
    let upstream = Router::new()
        .route(
            "/repos/owner/repo/contents",
            get(move || {
                let calls = root_calls.clone();
                async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    Json(json!({"ok": true}))
                }
            }),
        )
        .route(
            "/repos/owner/repo/contents/{*path}",
            get(move || {
                let calls = path_calls.clone();
                async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    Json(json!({"ok": true}))
                }
            }),
        );
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    for i in 0..30 {
        assert_eq!(
            status_of(&client, &format!("{url}/devjourney?path=file{i}")).await,
            StatusCode::OK
        );
    }
    assert_eq!(
        status_of(&client, &format!("{url}/devjourney?path=blocked")).await,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(calls.load(Ordering::SeqCst), 30);

    let body = matching_push();
    let response = signed_push(&client, &url, &body).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // Invalidation clears contents, never the spent hourly budget.
    let limited = client
        .get(format!("{url}/devjourney?path=after-invalidation"))
        .send()
        .await
        .unwrap();
    assert_eq!(limited.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(
        limited.headers()["retry-after"]
            .to_str()
            .unwrap()
            .parse::<u64>()
            .unwrap()
            > 0
    );
    assert_eq!(calls.load(Ordering::SeqCst), 30);
}

#[tokio::test]
async fn invalidation_preserves_the_upstream_cooldown() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let upstream = Router::new().route(
        "/repos/owner/repo/contents/{*path}",
        get(move || {
            let count = count.clone();
            async move {
                if count.fetch_add(1, Ordering::SeqCst) == 0 {
                    (StatusCode::FORBIDDEN, "private upstream error").into_response()
                } else {
                    Json(json!({"ok": true})).into_response()
                }
            }
        }),
    );
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();

    let throttled = client
        .get(format!("{url}/devjourney?path=first"))
        .send()
        .await
        .unwrap();
    assert_eq!(throttled.status(), StatusCode::FORBIDDEN);
    assert_eq!(throttled.headers()["retry-after"], "60");
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    let body = matching_push();
    let response = signed_push(&client, &url, &body).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    // The cooldown outlives invalidation, so an uncached read still fails closed.
    let limited = client
        .get(format!("{url}/devjourney?path=second"))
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
            >= 59
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn handler_rejects_oversized_signed_payloads_without_a_route_limit() {
    let (upstream, root, _, _) = contents_upstream();
    let base = serve(upstream).await;
    let state = Arc::new(
        DevJourney::new(
            reqwest::Client::new(),
            "owner".into(),
            "repo".into(),
            None,
            base,
        )
        .with_webhook(Some(SECRET.into()))
        .unwrap(),
    );
    let url = serve(
        Router::new()
            .route("/devjourney", get(proxy))
            .route("/devjourney/webhook", post(receive))
            .layer(DefaultBodyLimit::disable())
            .with_state(state),
    )
    .await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    let mut body = matching_push();
    body.resize(MAX_BODY_BYTES + 1, b' ');
    let response = signed_push(&client, &url, &body).await;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    assert_no_store(&response);
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(root.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn signed_trailing_json_is_rejected_without_invalidating_contents() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    let mut body = matching_push();
    body.extend_from_slice(b" {}");
    let response = signed_push(&client, &url, &body).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_no_store(&response);
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    assert_eq!(root.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn github_extra_fields_are_accepted_by_the_fixed_envelope_schema() {
    let (upstream, root, _, _) = contents_upstream();
    let url = service(upstream, Some(SECRET)).await;
    let client = reqwest::Client::new();
    let root_url = format!("{url}/devjourney");
    assert_eq!(status_of(&client, &root_url).await, StatusCode::OK);
    let body = serde_json::to_vec(&json!({
        "ref": "refs/heads/main",
        "deleted": false,
        "before": "0000000000000000000000000000000000000000",
        "after": "1111111111111111111111111111111111111111",
        "repository": {
            "full_name": "owner/repo",
            "default_branch": "main",
            "owner": {"login": "owner"},
            "private": false
        },
        "sender": {"login": "owner"},
        "commits": [{"message": "Update coursework", "added": ["R/README.md"]}]
    }))
    .unwrap();
    let response = signed_push(&client, &url, &body).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_no_store(&response);
    let fresh = client.get(&root_url).send().await.unwrap();
    assert_eq!(fresh.json::<Value>().await.unwrap()["revision"], 1);
    assert_eq!(root.load(Ordering::SeqCst), 2);
}
