use crate::config::ConfigStore;
use crate::connection::ConnectionManager;
use crate::events::EventHub;
use crate::ssh::HostKeyStore;
use crate::state::AppState;
use crate::storage::MetricStore;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
#[ignore = "requires Windows WebView2 and the local WebView smoke driver"]
fn native_webview_fixture() {
    let fixture = PathBuf::from(std::env::var_os("TRACELYN_WEBVIEW_FIXTURE").expect("fixture directory"));
    let port: u16 = std::env::var("TRACELYN_WEBVIEW_PORT").expect("fixture port").parse().unwrap();
    let config = ConfigStore::load_from(fixture.join("config.json")).unwrap();
    assert!(config.list_servers().is_empty());
    let host_keys = Arc::new(tokio::sync::Mutex::new(HostKeyStore::load_from(fixture.join("known_hosts.json")).unwrap()));
    let events = Arc::new(EventHub::new());
    let connections = ConnectionManager::new(host_keys.clone(), events.clone());
    let state = AppState::with_metrics(config, host_keys, events, connections, MetricStore::open_in_memory().unwrap());
    let kubernetes_enabled = std::env::var("TRACELYN_WEBVIEW_KUBERNETES").as_deref() != Ok("disabled");
    let infra_state = crate::infra::InfraState::with_kubernetes_enabled(kubernetes_enabled);

    let mut context = tauri::generate_context!();
    let window = &mut context.config_mut().app.windows[0];
    window.visible = false;
    window.data_directory = Some(fixture.join("browser"));
    window.additional_browser_args = Some(format!("--remote-debugging-port={port} --remote-debugging-address=127.0.0.1"));
    let app = crate::app_builder(state, infra_state).any_thread().build(context).unwrap();
    let handle = app.handle().clone();
    let stop = fixture.join("stop");
    std::thread::spawn(move || {
        let until = Instant::now() + Duration::from_secs(45);
        while !stop.is_file() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(100));
        }
        handle.exit(i32::from(!stop.is_file()));
    });

    assert_eq!(app.run_return(|_, _| {}), 0);
}
