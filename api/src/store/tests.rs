use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

async fn stores() -> Vec<SharedStore> {
    let url =
        std::env::var("TEST_REDIS_URL").expect("set TEST_REDIS_URL to an isolated test Valkey");
    let namespace = format!(
        "store-test-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let mut stores = Vec::new();
    for _ in 0..3 {
        stores.push(SharedStore::connect(&url, &namespace).await.unwrap());
    }
    stores
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn independent_replicas_coalesce_provider_refreshes_and_read_the_same_value() {
    let stores = stores().await;
    let calls = Arc::new(AtomicUsize::new(0));
    let mut tasks = tokio::task::JoinSet::new();
    for store in stores {
        let calls = calls.clone();
        tasks.spawn(async move {
            store
                .cached(
                    "discord",
                    Duration::from_secs(15),
                    Duration::from_secs(3),
                    || async {
                        calls.fetch_add(1, Ordering::SeqCst);
                        Ok(serde_json::json!({"status":"online"}))
                    },
                )
                .await
                .unwrap()
        });
    }
    while let Some(result) = tasks.join_next().await {
        assert_eq!(result.unwrap()["status"], "online");
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn failed_provider_reads_are_shared_without_running_the_next_fetch() {
    let stores = stores().await;
    let first = stores[0]
        .cached(
            "spotify",
            Duration::from_secs(10),
            Duration::from_secs(3),
            || async { Err::<Value, _>("Spotify endpoint failed".to_owned()) },
        )
        .await;
    let next = stores[1]
        .cached(
            "spotify",
            Duration::from_secs(10),
            Duration::from_secs(3),
            || async { Ok::<_, String>(serde_json::json!({"unexpected":"upstream refetched"})) },
        )
        .await;
    assert_eq!(first.unwrap_err(), "Spotify endpoint failed");
    assert_eq!(next.unwrap_err(), "Spotify endpoint failed");
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn ingress_replicas_spend_one_global_bucket() {
    let stores = stores().await;
    // Freeze the bucket's refill clock while bursting: no wall-clock timing assumptions.
    let clock: (u64, u64) = redis::cmd("TIME")
        .query_async(&mut stores[0].connection.clone())
        .await
        .unwrap();
    let _: () = redis::cmd("HSET")
        .arg(stores[0].key("ingress:api"))
        .arg("at")
        .arg(clock.0 * 1000 + 60_000)
        .arg("tokens")
        .arg(20)
        .query_async(&mut stores[0].connection.clone())
        .await
        .unwrap();
    for i in 0..20 {
        assert_eq!(stores[i % 3].admit().await.unwrap(), 0);
    }
    assert!(stores[2].admit().await.unwrap() > 0);
}

#[tokio::test]
#[ignore = "requires TEST_REDIS_URL"]
async fn expired_provider_payload_is_refreshed_by_another_replica() {
    let stores = stores().await;
    let first = stores[0]
        .cached(
            "github",
            Duration::from_secs(60),
            Duration::from_secs(3),
            || async { Ok(serde_json::json!({"total":100})) },
        )
        .await
        .unwrap();
    let _: () = redis::cmd("DEL")
        .arg(stores[0].key("cache:github"))
        .query_async(&mut stores[0].connection.clone())
        .await
        .unwrap();
    let next = stores[1]
        .cached(
            "github",
            Duration::from_secs(60),
            Duration::from_secs(3),
            || async { Ok(serde_json::json!({"total":101})) },
        )
        .await
        .unwrap();
    assert_eq!(first["total"], 100);
    assert_eq!(next["total"], 101);
}
