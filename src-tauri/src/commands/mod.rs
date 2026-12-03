pub mod apps;
pub mod diagnostics;
pub mod setup;
pub mod ops;
pub mod insight;
pub mod intel;
pub mod logs;
mod profiles;
pub mod redis;
pub mod storage_alerts;
pub mod webtraffic;
#[cfg(test)]
mod tests;

use crate::config::{AuthType, ConfigError, ServerRecord};
use crate::ssh::{approve_host_key, test_connection, ConnectionTestResult, HostKeyChallenge};
use crate::state::{AppState, ServerRuntime, ServerStatus};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertServerInput {
    pub id: Option<String>,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth_type: AuthType,
    pub key_path: Option<String>,
    pub labels: Vec<String>,
    pub password: Option<String>,
    pub key_passphrase: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestConnectionInput {
    pub server_id: Option<String>,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth_type: AuthType,
    pub key_path: Option<String>,
    pub password: Option<String>,
    pub key_passphrase: Option<String>,
}

fn map_err(err: impl ToString) -> String {
    err.to_string()
}

#[tauri::command]
pub fn list_servers(state: State<AppState>) -> Result<Vec<ServerRecord>, String> {
    let config = state.config.lock();
    Ok(config.list_servers().to_vec())
}

#[tauri::command]
pub fn list_server_statuses(state: State<AppState>) -> Vec<ServerStatus> {
    state.all_statuses()
}

#[tauri::command]
pub fn upsert_server(
    state: State<AppState>,
    input: UpsertServerInput,
) -> Result<ServerRecord, String> {
    profiles::save(&mut state.config.lock(), input)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerRemoval {
    cleanup_pending: bool,
}

#[tauri::command]
pub async fn delete_server(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<ServerRemoval, String> {
    let _lifecycle = state.server_lifecycle.lock().await;
    profiles::remove(&mut state.config.lock(), &id)?;
    state.connections.disconnect(&id).await;
    state.ops.drop_server(&id).await;
    let cleanup_pending = {
        let mut config = state.config.lock();
        let db = state.metrics.lock();
        if let Err(error) = crate::infra::finish_server_removals(&mut config, db.connection()) {
            eprintln!("Server infrastructure cleanup will retry: {error}");
        }
        config.pending_infra_removals().contains(&id)
    };
    state.set_runtime(&id, ServerRuntime::default());
    let _ = app.emit("server-statuses", &state.all_statuses());
    Ok(ServerRemoval { cleanup_pending })
}

#[tauri::command]
pub async fn test_server_connection(
    state: State<'_, AppState>,
    input: TestConnectionInput,
) -> Result<ConnectionTestResult, ConnectionTestError> {
    let server = resolve_server_input(&state, &input).map_err(ConnectionTestError::Message)?;
    let password_override = input.password.filter(|p| !p.is_empty());
    let key_passphrase_override = input.key_passphrase.filter(|p| !p.is_empty());
    test_connection(
        &server,
        password_override,
        key_passphrase_override,
        state.host_keys.clone(),
    )
    .await
    .map_err(|error| match error.host_key_challenge() {
        Some(challenge) => ConnectionTestError::HostKey {
            host_key: challenge.clone(),
        },
        None => ConnectionTestError::Message(error.to_string()),
    })
}

#[derive(Serialize)]
#[serde(untagged)]
pub enum ConnectionTestError {
    HostKey {
        #[serde(rename = "hostKey")]
        host_key: HostKeyChallenge,
    },
    Message(String),
}

#[tauri::command]
pub async fn approve_ssh_host_key(
    state: State<'_, AppState>,
    review: HostKeyChallenge,
) -> Result<(), String> {
    approve_host_key(review, state.host_keys.clone())
        .await
        .map_err(map_err)
}

#[tauri::command]
pub async fn connect_server(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<ServerStatus, String> {
    let _lifecycle = state.server_lifecycle.lock().await;
    let server = {
        let config = state.config.lock();
        config.get_server(&id).map_err(map_err)?.clone()
    };

    state
        .connections
        .connect(app.clone(), server)
        .await
        .map_err(map_err)?;

    Ok(state
        .all_statuses()
        .into_iter()
        .find(|s| s.id == id)
        .expect("server status"))
}

#[tauri::command]
pub async fn disconnect_server(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<ServerStatus, String> {
    let _lifecycle = state.server_lifecycle.lock().await;
    state.config.lock().get_server(&id).map_err(map_err)?;
    state.connections.disconnect(&id).await;
    state.ops.drop_server(&id).await;
    state.set_runtime(&id, ServerRuntime::default());
    let _ = app.emit("server-statuses", &state.all_statuses());
    Ok(state
        .all_statuses()
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| ConfigError::NotFound(id).to_string())?)
}

#[tauri::command]
pub fn subscribe_overview_metrics(state: State<AppState>) {
    state.event_hub.subscribe_overview();
}

#[tauri::command]
pub fn unsubscribe_overview_metrics(state: State<AppState>) {
    state.event_hub.unsubscribe_overview();
}

#[tauri::command]
pub fn subscribe_server_metrics(state: State<AppState>, server_id: String) -> Result<(), String> {
    state.require_server(&server_id)?;
    state.event_hub.subscribe_server_detail(&server_id);
    Ok(())
}

#[tauri::command]
pub fn unsubscribe_server_metrics(state: State<AppState>, server_id: String) {
    state.event_hub.unsubscribe_server_detail(&server_id);
}

#[tauri::command]
pub fn subscribe_web_traffic(state: State<AppState>, server_id: String) -> Result<(), String> {
    state.require_server(&server_id)?;
    state.event_hub.subscribe_web_traffic(&server_id);
    Ok(())
}

#[tauri::command]
pub fn unsubscribe_web_traffic(state: State<AppState>, server_id: String) {
    state.event_hub.unsubscribe_web_traffic(&server_id);
}

#[tauri::command]
pub fn subscribe_apm_metrics(state: State<AppState>, server_id: String) -> Result<(), String> {
    state.require_server(&server_id)?;
    state.event_hub.subscribe_apm(&server_id);
    Ok(())
}

#[tauri::command]
pub fn unsubscribe_apm_metrics(state: State<AppState>, server_id: String) {
    state.event_hub.unsubscribe_apm(&server_id);
}

#[tauri::command]
pub fn subscribe_redis_metrics(state: State<AppState>, server_id: String) -> Result<(), String> {
    state.require_server(&server_id)?;
    state.event_hub.subscribe_redis(&server_id);
    Ok(())
}

#[tauri::command]
pub fn unsubscribe_redis_metrics(state: State<AppState>, server_id: String) {
    state.event_hub.unsubscribe_redis(&server_id);
}

fn resolve_server_input(
    state: &AppState,
    input: &TestConnectionInput,
) -> Result<ServerRecord, String> {
    if let Some(id) = &input.server_id {
        let config = state.config.lock();
        return config.get_server(id).map_err(map_err).cloned();
    }
    Ok(ServerRecord {
        id: "ephemeral".into(),
        name: input.name.clone(),
        host: input.host.clone(),
        port: input.port,
        username: input.username.clone(),
        auth_type: input.auth_type.clone(),
        key_path: input.key_path.clone(),
        labels: vec![],
    })
}
