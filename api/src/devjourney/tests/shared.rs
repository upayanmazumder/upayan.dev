//! Coordinator-backed tests against a real, dedicated Valkey (`TEST_REDIS_URL`). Each simulated
//! replica is an independent `DevJourney` with its own store connection and HTTP listener, and
//! every test uses a fresh namespace. Run with `cargo test -- --include-ignored`.

use super::*;
use crate::store::SharedStore;
use axum::extract::Path;
use tokio::{
    io::copy_bidirectional,
    net::{TcpListener, TcpStream},
    sync::Notify,
    task::JoinSet,
};

fn redis_url() -> String {
    std::env::var("TEST_REDIS_URL").expect("set TEST_REDIS_URL to a dedicated test Valkey")
}

fn namespace() -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!(
        "devjourney-test-{}-{nanos}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    )
}

async fn connect(url: &str, namespace: &str) -> SharedStore {
    SharedStore::connect(url, namespace)
        .await
        .expect("TEST_REDIS_URL must reach the test Valkey")
}

struct Replica {
    url: String,
    instance: Arc<DevJourney>,
}

/// One GitHub stand-in, and one independent proxy per store, like separate API pods.
async fn replicas(github: Router, token: Option<&str>, stores: Vec<SharedStore>) -> Vec<Replica> {
    let base = serve(github).await;
    let mut replicas = Vec::new();
    for store in stores {
        let instance = Arc::new(
            DevJourney::new(
                reqwest::Client::new(),
                "owner".into(),
                "repo".into(),
                token.map(Into::into),
                base.clone(),
            )
            .with_store(Some(store)),
        );
        let url = serve(
            Router::new()
                .route("/devjourney", get(proxy))
                .with_state(instance.clone()),
        )
        .await;
        replicas.push(Replica { url, instance });
    }
    replicas
}

async fn cluster(upstream: Router, token: Option<&str>, count: usize) -> Vec<Replica> {
    let (url, namespace) = (redis_url(), namespace());
    let mut stores = Vec::new();
    for _ in 0..count {
        stores.push(connect(&url, &namespace).await);
    }
    replicas(upstream, token, stores).await
}

fn coordinator(replica: &Replica) -> &SharedCache {
    replica.instance.shared.as_ref().unwrap()
}

async fn query<T: redis::FromRedisValue>(replica: &Replica, command: &redis::Cmd) -> T {
    command
        .query_async(&mut coordinator(replica).store.connection.clone())
        .await
        .unwrap()
}

async fn request(client: &reqwest::Client, replica: &Replica, path: &str) -> reqwest::Response {
    client
        .get(format!("{}/devjourney", replica.url))
        .query(&[("path", path)])
        .send()
        .await
        .unwrap()
}

async fn status(client: &reqwest::Client, replica: &Replica, path: &str) -> StatusCode {
    request(client, replica, path).await.status()
}

fn retry_after(response: &reqwest::Response) -> u64 {
    response.headers()["retry-after"]
        .to_str()
        .unwrap()
        .parse()
        .unwrap()
}

/// A TCP relay in front of the test Valkey that can be cut to simulate a coordinator outage.
struct Relay {
    url: String,
    accept: tokio::task::JoinHandle<()>,
    connections: Arc<Mutex<JoinSet<()>>>,
}

impl Relay {
    async fn start(target: &str) -> Self {
        let mut url = reqwest::Url::parse(target).expect("TEST_REDIS_URL must be a redis:// URL");
        let host = url.host_str().expect("TEST_REDIS_URL must name a TCP host");
        let upstream = format!("{host}:{}", url.port().unwrap_or(6379));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        url.set_host(Some("127.0.0.1")).unwrap();
        url.set_port(Some(port)).unwrap();
        let connections = Arc::new(Mutex::new(JoinSet::new()));
        let accept = tokio::spawn({
            let connections = connections.clone();
            async move {
                while let Ok((mut inbound, _)) = listener.accept().await {
                    let upstream = upstream.clone();
                    connections.lock().await.spawn(async move {
                        if let Ok(mut outbound) = TcpStream::connect(upstream).await {
                            let _ = copy_bidirectional(&mut inbound, &mut outbound).await;
                        }
                    });
                }
            }
        });
        Self {
            url: url.into(),
            accept,
            connections,
        }
    }

    /// Closes the listener and every relayed connection, so reconnects are refused too.
    async fn cut(self) {
        self.accept.abort();
        let _ = self.accept.await;
        self.connections.lock().await.shutdown().await;
    }
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn replicas_share_one_root_fetch_and_its_cached_result() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let replicas = cluster(
        Router::new().route(
            "/repos/owner/repo/contents",
            get(move || {
                let count = count.clone();
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    // Keep the fetch in flight until every replica's readers are waiting on it.
                    tokio::time::sleep(Duration::from_millis(300)).await;
                    Json(json!([{"name":"notes", "type":"dir"}]))
                }
            }),
        ),
        None,
        3,
    )
    .await;
    let client = reqwest::Client::new();
    let mut tasks = JoinSet::new();
    for i in 0..9 {
        let client = client.clone();
        let url = format!("{}/devjourney", replicas[i % 3].url);
        tasks.spawn(async move {
            let response = client.get(url).send().await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            response.json::<Value>().await.unwrap()
        });
    }
    while let Some(body) = tasks.join_next().await {
        assert_eq!(body.unwrap()[0]["name"], "notes");
    }
    for replica in &replicas {
        assert_eq!(status(&client, replica, "").await, StatusCode::OK);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let keys = &coordinator(&replicas[0]).keys;
    assert_eq!(
        query::<usize>(&replicas[0], redis::cmd("ZCARD").arg(&keys.calls)).await,
        1
    );
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn distinct_paths_across_replicas_cannot_multiply_the_hourly_budget() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let replicas = cluster(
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
        3,
    )
    .await;
    let client = reqwest::Client::new();
    for i in 0..30 {
        assert_eq!(
            status(&client, &replicas[i % 3], &format!("file{i}")).await,
            StatusCode::OK
        );
    }
    for replica in &replicas {
        let response = request(&client, replica, "another").await;
        assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(retry_after(&response) > 0);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 30);
    // Every replica still serves contents that another replica cached.
    for (i, replica) in replicas.iter().enumerate() {
        assert_eq!(
            status(&client, replica, &format!("file{}", i + 1)).await,
            StatusCode::OK
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 30);
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn throttling_seen_by_one_replica_cools_down_every_replica() {
    for throttle in [StatusCode::FORBIDDEN, StatusCode::TOO_MANY_REQUESTS] {
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let replicas = cluster(
            Router::new().route(
                "/repos/owner/repo/contents/{*path}",
                get(move |Path(path): Path<String>| {
                    let count = count.clone();
                    async move {
                        count.fetch_add(1, Ordering::SeqCst);
                        if path == "cached" {
                            Json(json!({"content":"aGVsbG8="})).into_response()
                        } else {
                            (throttle, [("retry-after", "120")], "private upstream error")
                                .into_response()
                        }
                    }
                }),
            ),
            None,
            2,
        )
        .await;
        let client = reqwest::Client::new();
        assert_eq!(
            status(&client, &replicas[0], "cached").await,
            StatusCode::OK
        );
        let throttled = request(&client, &replicas[0], "first").await;
        assert_eq!(throttled.status(), throttle);
        assert_eq!(throttled.headers()["retry-after"], "120");
        assert!(
            !throttled
                .text()
                .await
                .unwrap()
                .contains("private upstream error")
        );
        let blocked = request(&client, &replicas[1], "second").await;
        assert_eq!(blocked.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert!(retry_after(&blocked) >= 119);
        // Cached contents, and the cached throttled reply, stay available on the other replica.
        assert_eq!(
            status(&client, &replicas[1], "cached").await,
            StatusCode::OK
        );
        assert_eq!(status(&client, &replicas[1], "first").await, throttle);
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        // Once the shared cooldown expires, any replica may reach GitHub again.
        let keys = &coordinator(&replicas[1]).keys;
        query::<()>(&replicas[1], redis::cmd("DEL").arg(&keys.cooldown)).await;
        assert_eq!(status(&client, &replicas[1], "second").await, throttle);
        assert_eq!(calls.load(Ordering::SeqCst), 3);
    }
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn shared_cache_stays_bounded_without_evicting_budget_state() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let large = Bytes::from(format!("\"{}\"", "a".repeat(MAX_RESPONSE_BYTES - 2)));
    let replicas = cluster(
        Router::new().route(
            "/repos/owner/repo/contents/{*path}",
            get(move |Path(path): Path<String>| {
                let (count, large) = (count.clone(), large.clone());
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    if path.starts_with("large") {
                        large.into_response()
                    } else {
                        Json(json!({"path":path})).into_response()
                    }
                }
            }),
        ),
        Some("dedicated-test-token"),
        2,
    )
    .await;
    let client = reqwest::Client::new();
    let replica = &replicas[0];
    let keys = &coordinator(replica).keys;
    let cached = move |path: String| async move {
        query::<bool>(replica, redis::cmd("HEXISTS").arg(&keys.meta).arg(path)).await
    };
    for i in 0..MAX_ENTRIES + 2 {
        assert_eq!(
            status(&client, &replicas[i % 2], &format!("file{i}")).await,
            StatusCode::OK
        );
    }
    for key in [&keys.body, &keys.meta] {
        assert_eq!(
            query::<usize>(replica, redis::cmd("HLEN").arg(key)).await,
            MAX_ENTRIES
        );
    }
    assert_eq!(
        query::<usize>(replica, redis::cmd("ZCARD").arg(&keys.order)).await,
        MAX_ENTRIES
    );
    assert!(!cached("file0".into()).await);
    assert!(!cached("file1".into()).await);
    assert!(cached(format!("file{}", MAX_ENTRIES + 1)).await);

    for i in 0..5 {
        assert_eq!(
            status(&client, &replicas[i % 2], &format!("large{i}")).await,
            StatusCode::OK
        );
    }
    let mut bytes = 0;
    for path in query::<Vec<String>>(replica, redis::cmd("HKEYS").arg(&keys.body)).await {
        bytes += query::<usize>(replica, redis::cmd("HSTRLEN").arg(&keys.body).arg(path)).await;
    }
    assert!(bytes <= MAX_CACHE_BYTES);
    assert!(!cached("large0".into()).await);
    assert!(cached("large4".into()).await);

    // Budget state lives outside the cache: evictions never refund a spent request.
    let spent = MAX_ENTRIES + 7;
    assert_eq!(
        query::<usize>(replica, redis::cmd("ZCARD").arg(&keys.calls)).await,
        spent
    );
    assert_eq!(status(&client, replica, "file0").await, StatusCode::OK);
    assert_eq!(
        query::<usize>(replica, redis::cmd("ZCARD").arg(&keys.calls)).await,
        spent + 1
    );
    assert_eq!(calls.load(Ordering::SeqCst), spent + 1);
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn cancelled_fetch_keeps_its_budget_unit_and_its_lease_expires() {
    let calls = Arc::new(AtomicUsize::new(0));
    let started = Arc::new(Notify::new());
    let (count, notify) = (calls.clone(), started.clone());
    let replicas = cluster(
        Router::new().route(
            "/repos/owner/repo/contents/{*path}",
            get(move || {
                let (count, notify) = (count.clone(), notify.clone());
                async move {
                    if count.fetch_add(1, Ordering::SeqCst) == 0 {
                        notify.notify_one();
                        std::future::pending::<()>().await;
                    }
                    Json(json!({"content":"aGVsbG8="}))
                }
            }),
        ),
        None,
        2,
    )
    .await;
    let owner = replicas[0].instance.clone();
    let url = owner.url(Some("slow")).unwrap();
    let task = tokio::spawn(async move { owner.read("slow".into(), url).await });
    started.notified().await;
    task.abort();
    assert!(matches!(task.await, Err(error) if error.is_cancelled()));

    let replica = &replicas[1];
    let keys = &coordinator(replica).keys;
    assert_eq!(
        query::<usize>(replica, redis::cmd("ZCARD").arg(&keys.calls)).await,
        1
    );
    let lease = query::<i64>(replica, redis::cmd("PTTL").arg(&keys.lease)).await;
    assert!(lease > 0 && lease <= LEASE_TTL.as_millis() as i64);
    // Fast-forward the abandoned lease's expiry instead of sleeping through it.
    query::<()>(replica, redis::cmd("PEXPIRE").arg(&keys.lease).arg(100)).await;
    let client = reqwest::Client::new();
    assert_eq!(status(&client, replica, "slow").await, StatusCode::OK);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(
        query::<usize>(replica, redis::cmd("ZCARD").arg(&keys.calls)).await,
        2
    );
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn stale_lease_owner_cannot_overwrite_the_next_owners_result() {
    let calls = Arc::new(AtomicUsize::new(0));
    let (started, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let (count, notify, gate) = (calls.clone(), started.clone(), release.clone());
    let replicas = cluster(
        Router::new().route(
            "/repos/owner/repo/contents",
            get(move || {
                let (count, notify, gate) = (count.clone(), notify.clone(), gate.clone());
                async move {
                    let revision = count.fetch_add(1, Ordering::SeqCst);
                    if revision == 0 {
                        notify.notify_one();
                        gate.notified().await;
                    }
                    Json(json!({"revision":revision}))
                }
            }),
        ),
        None,
        2,
    )
    .await;
    let client = reqwest::Client::new();
    let stale = tokio::spawn({
        let (client, url) = (client.clone(), format!("{}/devjourney", replicas[0].url));
        async move {
            client
                .get(url)
                .send()
                .await
                .unwrap()
                .json::<Value>()
                .await
                .unwrap()
        }
    });
    started.notified().await;
    // The first owner's lease expires while its GitHub request is still in flight.
    let keys = &coordinator(&replicas[1]).keys;
    query::<()>(&replicas[1], redis::cmd("DEL").arg(&keys.lease)).await;
    let revision = |response: reqwest::Response| async move {
        response.json::<Value>().await.unwrap()["revision"].clone()
    };
    assert_eq!(revision(request(&client, &replicas[1], "").await).await, 1);
    release.notify_one();
    // The stale owner's caller still gets its own reply, but it is never cached.
    assert_eq!(stale.await.unwrap()["revision"], 0);
    for replica in &replicas {
        assert_eq!(revision(request(&client, replica, "").await).await, 1);
    }
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn coordinator_outage_fails_closed_without_a_local_fallback() {
    let (url, namespace) = (redis_url(), namespace());
    let relay = Relay::start(&url).await;
    let stores = vec![
        connect(&relay.url, &namespace).await,
        connect(&url, &namespace).await,
    ];
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let replicas = replicas(
        Router::new().route(
            "/repos/owner/repo/contents/{*path}",
            get(move || {
                let count = count.clone();
                async move {
                    count.fetch_add(1, Ordering::SeqCst);
                    Json(json!({"content":"aGVsbG8="}))
                }
            }),
        ),
        None,
        stores,
    )
    .await;
    let client = reqwest::Client::new();
    assert_eq!(
        status(&client, &replicas[0], "cached").await,
        StatusCode::OK
    );
    relay.cut().await;
    // Neither the path this replica fetched itself nor a new one is served from process memory.
    for path in ["cached", "new"] {
        let response = request(&client, &replicas[0], path).await;
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(response.headers()["cache-control"], "no-store");
        assert_eq!(retry_after(&response), 5);
        assert_eq!(
            response.json::<Value>().await.unwrap(),
            json!({"error":"GitHub contents cache unavailable"})
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    // The coordinator itself is intact for replicas that can still reach it.
    assert_eq!(
        status(&client, &replicas[1], "cached").await,
        StatusCode::OK
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
