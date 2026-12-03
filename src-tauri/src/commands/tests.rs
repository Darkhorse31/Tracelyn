use super::{apps, insight, logs, ops};
use crate::apps::{upsert_manual_app, TracelynApp};
use crate::config::{AuthType, ConfigStore, ServerRecord};
use crate::connection::ConnectionManager;
use crate::events::EventHub;
use crate::ssh::HostKeyStore;
use crate::state::AppState;
use crate::storage::MetricStore;
use serde_json::json;
use std::sync::Arc;

#[test]
fn copied_release_profile_retains_server_trust_and_metric_history() {
    use crate::secrets::SecretKind;
    use crate::storage::query_metrics;
    use russh::keys::PublicKey;
    use rusqlite::Connection;
    use std::fs;

    let backup = std::env::temp_dir().join(format!("tracelyn-upgrade-{}", uuid::Uuid::new_v4()));
    let restored = backup.join("restored");
    fs::create_dir(&backup).unwrap();
    fs::create_dir(&restored).unwrap();
    fs::write(
        backup.join("config.json"),
        r#"{"servers":[{"id":"release-server","name":"Legacy profile","host":"fixture.invalid","port":22,"username":"monitor","authType":"key","keyPath":"fixture-key"}]}"#,
    )
    .unwrap();
    fs::write(
        backup.join("known_hosts.json"),
        r#"{"entries":{"fixture.invalid:22":"SHA256:bbXpuKG6zhzdmnxq256TlqzFBzRl2f6OOg722cYNbU8="}}"#,
    )
    .unwrap();

    // Seed the published v1.0.0 rollup table independently of the current schema.
    let legacy = Connection::open(backup.join("metrics.db")).unwrap();
    legacy
        .execute_batch(
            "CREATE TABLE metric_rollup (
                server_id TEXT NOT NULL,
                metric_key TEXT NOT NULL,
                bucket_ts_ms INTEGER NOT NULL,
                min_value REAL NOT NULL,
                max_value REAL NOT NULL,
                avg_value REAL NOT NULL,
                sample_count INTEGER NOT NULL,
                PRIMARY KEY (server_id, metric_key, bucket_ts_ms)
            );
            INSERT INTO metric_rollup VALUES ('release-server', 'cpu.usage', 60000, 10, 30, 20, 3);",
        )
        .unwrap();
    legacy.close().unwrap();
    for name in ["config.json", "known_hosts.json", "metrics.db"] {
        fs::copy(backup.join(name), restored.join(name)).unwrap();
    }

    let config = ConfigStore::load_from(restored.join("config.json")).unwrap();
    let profile = config.get_server("release-server").unwrap();
    assert_eq!(profile.auth_type, AuthType::Key);
    assert_eq!(profile.key_path.as_deref(), Some("fixture-key"));
    assert_eq!(
        SecretKind::KeyPassphrase.account(&profile.id),
        "server:release-server:key_passphrase"
    );
    let host_keys = HostKeyStore::load_from(restored.join("known_hosts.json")).unwrap();
    let key = PublicKey::from_openssh(
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea",
    )
    .unwrap();
    host_keys.verify(&profile.host, profile.port, &key).unwrap();

    for _ in 0..2 {
        let store = MetricStore::open(restored.join("metrics.db")).unwrap();
        let result =
            query_metrics(&store, &profile.id, "cpu.usage", 0, 8 * 86_400_000, false).unwrap();
        assert_eq!(result.points.len(), 1);
        let point = &result.points[0];
        assert_eq!(
            (point.ts_ms, point.value, point.min, point.max),
            (60_000, 20.0, Some(10.0), Some(30.0))
        );
    }

    for directory in [&restored, &backup] {
        for name in ["config.json", "known_hosts.json", "metrics.db"] {
            fs::remove_file(directory.join(name)).unwrap();
        }
        fs::remove_dir(directory).unwrap();
    }
}

fn fixture_state() -> AppState {
    let path = std::env::temp_dir().join(format!("tracelyn-ipc-{}", uuid::Uuid::new_v4()));
    let mut config = ConfigStore::load_from(path.join("config.json")).unwrap();
    for id in ["server-a", "server-b"] {
        config
            .upsert_server(ServerRecord {
                id: id.into(),
                name: id.into(),
                host: "fixture.invalid".into(),
                port: 22,
                username: "fixture".into(),
                auth_type: AuthType::Key,
                key_path: None,
                labels: vec![],
            })
            .unwrap();
    }
    let host_keys = HostKeyStore::load_from(path.join("known_hosts.json")).unwrap();
    let host_keys = Arc::new(tokio::sync::Mutex::new(host_keys));
    let hub = Arc::new(EventHub::new());
    let manager = ConnectionManager::new(host_keys.clone(), hub.clone());
    AppState::with_metrics(config, host_keys, hub, manager, MetricStore::open_in_memory().unwrap())
}

fn fixture_app(server_id: &str, id: &str) -> TracelynApp {
    serde_json::from_value(json!({
        "id": id, "serverId": server_id, "name": "Fixture", "kind": "manual", "origin": "manual",
        "status": "unknown", "hidden": false, "pids": [], "ports": [], "domains": [], "tags": [],
        "logSources": [], "linkedAppIds": []
    })).unwrap()
}

#[test]
fn app_and_log_commands_reject_unknown_and_cross_server_references() {
    let state = fixture_state();
    let app_a = "manual-0c6808e1-126b-4d71-99a6-856bd7d95efa";
    let app_b = "manual-4fe73983-2c6d-493e-935a-aa915d4c5063";
    for (server, id) in [("server-a", app_a), ("server-b", app_b)] {
        let row = fixture_app(server, id);
        upsert_manual_app(state.metrics.lock().connection(), &row).unwrap();
    }

    assert!(state.require_server("unknown").is_err());
    assert!(apps::save_manual_app(&state, fixture_app("unknown", app_a)).is_err());
    assert!(apps::hide_scoped_app(&state, "server-a", app_b, true).is_err());
    assert!(apps::save_manual_app(&state, fixture_app("server-a", app_b)).is_err());
    let merge = apps::MergeAppsInput {
        server_id: "server-a".into(), primary_id: app_a.into(), duplicate_ids: vec![app_b.into()],
    };
    assert!(apps::merge_scoped_apps(&state, merge).is_err());
    assert!(logs::subscribe_scoped(&state, "server-a", vec![app_b.into()], vec![]).is_err());
    assert!(state.log_filter("server-a").app_ids.is_empty());
    logs::subscribe_scoped(&state, "server-a", vec![app_a.into()], vec![]).unwrap();
    assert_eq!(state.log_filter("server-a").app_ids, [app_a]);

    assert!(apps::scoped_app(&state, "server-a", app_b).unwrap().is_none());
    let unrelated = apps::scoped_app(&state, "server-b", app_b).unwrap().unwrap();
    assert!(!unrelated.hidden);
    let new = fixture_app("server-a", "manual-2dbaf313-5a9e-48c6-8b42-d49c2d9338d4");
    assert!(apps::save_manual_app(&state, new).is_ok());
}

#[test]
fn tracing_paths_allow_only_a_valid_server_or_an_application_it_owns() {
    let state = fixture_state();
    crate::insight::store::migrate(state.metrics.lock().connection()).unwrap();
    let app_b = fixture_app("server-b", "manual-4fe73983-2c6d-493e-935a-aa915d4c5063");
    upsert_manual_app(state.metrics.lock().connection(), &app_b).unwrap();
    let paths = vec!["/var/log/fixture.jsonl".into()];
    assert!(insight::save_otel_paths(&state, "unknown", "", paths.clone()).is_err());
    assert!(insight::save_otel_paths(&state, "server-a", &app_b.id, paths.clone()).is_err());
    assert!(insight::save_otel_paths(&state, "server-a", "", vec!["relative.log".into()]).is_err());
    insight::save_otel_paths(&state, "server-a", "", paths.clone()).unwrap();
    insight::save_otel_paths(&state, "server-b", &app_b.id, paths).unwrap();
}

#[test]
fn remote_mutations_require_an_explicit_operations_setting() {
    let state = fixture_state();
    let denied = ops::require_operations(&state).unwrap_err();
    assert!(denied.contains("Operations mode is off"));
    crate::ops::set_operations_enabled(state.metrics.lock().connection(), true).unwrap();
    assert!(ops::require_operations(&state).is_ok());
    crate::ops::set_operations_enabled(state.metrics.lock().connection(), false).unwrap();
    assert!(ops::require_operations(&state).is_err());
}
