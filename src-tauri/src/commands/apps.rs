use crate::apps::{set_app_hidden, store, types::LogSourceKind, upsert_manual_app, TracelynApp};
use crate::state::AppState;
use serde::Deserialize;
use std::collections::HashSet;
use tauri::{AppHandle, Emitter, State};

pub(super) fn scoped_app(
    state: &AppState,
    server_id: &str,
    app_id: &str,
) -> Result<Option<TracelynApp>, String> {
    if let Some(app) = state.cached_app(server_id, app_id) {
        return Ok(Some(app));
    }
    store::registered_app(state.metrics.lock().connection(), server_id, app_id)
        .map_err(|error| error.to_string())
}

pub(super) fn require_app(
    state: &AppState,
    server_id: &str,
    app_id: &str,
) -> Result<TracelynApp, String> {
    scoped_app(state, server_id, app_id)?
        .ok_or_else(|| "Application does not belong to the selected server.".into())
}

#[tauri::command]
pub fn list_apps(state: State<AppState>, server_id: String) -> Result<Vec<TracelynApp>, String> {
    state.require_server(&server_id)?;
    Ok(state.apps_for_server(&server_id))
}

#[tauri::command]
pub fn get_app(
    state: State<AppState>,
    server_id: String,
    app_id: String,
) -> Result<Option<TracelynApp>, String> {
    state.require_server(&server_id)?;
    scoped_app(&state, &server_id, &app_id)
}

#[tauri::command]
pub fn upsert_manual_app_cmd(
    state: State<AppState>,
    app: TracelynApp,
) -> Result<TracelynApp, String> {
    save_manual_app(&state, app)
}

pub(super) fn save_manual_app(state: &AppState, app: TracelynApp) -> Result<TracelynApp, String> {
    let config = state.config.lock();
    config.get_server(&app.server_id).map_err(|error| error.to_string())?;
    let existing = scoped_app(&state, &app.server_id, &app.id)?;
    let mut app = app;
    validate_manual_app(&app, existing.as_ref())?;
    for linked_id in &app.linked_app_ids {
        require_app(&state, &app.server_id, linked_id)?;
    }
    app.origin = crate::apps::types::AppOrigin::Manual;
    let db = state.metrics.lock();
    if existing.is_none()
        && (state.app_id_on_other_server(&app.server_id, &app.id)
            || store::app_id_on_other_server(db.connection(), &app.server_id, &app.id)
                .map_err(|error| error.to_string())?)
    {
        return Err("Application ID is already in use by another server.".into());
    }
    upsert_manual_app(db.connection(), &app).map_err(|e| e.to_string())?;
    drop(db);
    state.upsert_cached_app(&app);
    let apps = state.apps_for_server(&app.server_id);
    state.event_hub.push_apps(&app.server_id, apps);
    Ok(app)
}

fn validate_manual_app(app: &TracelynApp, existing: Option<&TracelynApp>) -> Result<(), String> {
    if existing.is_none()
        && !app.id.strip_prefix("manual-").is_some_and(|id| uuid::Uuid::parse_str(id).is_ok())
    {
        return Err("A new application requires a manual application ID.".into());
    }
    if app.name.trim().is_empty() || app.name.len() > 512 || app.name.chars().any(char::is_control) {
        return Err("Enter a valid application name.".into());
    }
    if app.log_sources.len() > 64 || app.linked_app_ids.len() > 128 {
        return Err("Application has too many log sources or links.".into());
    }
    if let Some(cwd) = &app.cwd {
        crate::ssh::validate_remote_path(cwd)?;
    }
    for source in &app.log_sources {
        crate::logs::follow::validate_source(source)?;
        if source.kind != LogSourceKind::Custom && !existing.is_some_and(|saved| {
            saved.log_sources.iter().any(|old| old.id == source.id && old.kind == source.kind
                && old.path == source.path && old.container_id == source.container_id)
        }) {
            return Err("Add log files as custom paths. Discovered sources come from the server.".into());
        }
    }
    Ok(())
}

#[tauri::command]
pub fn hide_app(
    state: State<AppState>,
    server_id: String,
    app_id: String,
    hidden: bool,
) -> Result<(), String> {
    hide_scoped_app(&state, &server_id, &app_id, hidden)
}

pub(super) fn hide_scoped_app(state: &AppState, server_id: &str, app_id: &str, hidden: bool) -> Result<(), String> {
    let config = state.config.lock();
    config.get_server(server_id).map_err(|error| error.to_string())?;
    require_app(state, server_id, app_id)?;
    let store = state.metrics.lock();
    set_app_hidden(store.connection(), server_id, app_id, hidden).map_err(|e| e.to_string())?;
    drop(store);
    state.set_app_hidden_cache(server_id, app_id, hidden);
    state
        .event_hub
        .push_apps(server_id, state.apps_for_server(server_id));
    Ok(())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MergeAppsInput {
    pub server_id: String,
    pub primary_id: String,
    pub duplicate_ids: Vec<String>,
}

#[tauri::command]
pub fn merge_apps(state: State<AppState>, input: MergeAppsInput) -> Result<TracelynApp, String> {
    merge_scoped_apps(&state, input)
}

pub(super) fn merge_scoped_apps(state: &AppState, input: MergeAppsInput) -> Result<TracelynApp, String> {
    let config = state.config.lock();
    config.get_server(&input.server_id).map_err(|error| error.to_string())?;
    let mut merged = require_app(&state, &input.server_id, &input.primary_id)?;
    validate_merge(&input, |id| require_app(&state, &input.server_id, id).map(|_| ()))?;
    {
        let store = state.metrics.lock();
        let tx = store.connection().unchecked_transaction().map_err(|error| error.to_string())?;
        for dup_id in &input.duplicate_ids {
            if !merged.linked_app_ids.iter().any(|id| id == dup_id) {
                merged.linked_app_ids.push(dup_id.clone());
            }
            set_app_hidden(&tx, &input.server_id, dup_id, true).map_err(|e| e.to_string())?;
        }
        upsert_manual_app(&tx, &merged).map_err(|e| e.to_string())?;
        tx.commit().map_err(|error| error.to_string())?;
    }
    for dup_id in &input.duplicate_ids {
        state.set_app_hidden_cache(&input.server_id, dup_id, true);
    }
    state.upsert_cached_app(&merged);
    state
        .event_hub
        .push_apps(&input.server_id, state.apps_for_server(&input.server_id));
    Ok(merged)
}

fn validate_merge(input: &MergeAppsInput, validate_app: impl Fn(&str) -> Result<(), String>) -> Result<(), String> {
    if !(1..=100).contains(&input.duplicate_ids.len()) {
        return Err("Select between one and 100 duplicate applications.".into());
    }
    let mut seen = HashSet::from([input.primary_id.as_str()]);
    for id in &input.duplicate_ids {
        if !seen.insert(id) {
            return Err("Select distinct primary and duplicate applications.".into());
        }
        validate_app(id)?;
    }
    Ok(())
}

#[tauri::command]
pub async fn rediscover_apps(
    app: AppHandle,
    state: State<'_, AppState>,
    server_id: String,
) -> Result<Vec<TracelynApp>, String> {
    state.require_server(&server_id)?;
    state.request_app_rediscovery(&server_id);
    let apps = state.apps_for_server(&server_id);
    let _ = app.emit(&format!("apps-updated:{}", server_id), &apps);
    Ok(apps)
}

#[tauri::command]
pub fn subscribe_apps(state: State<AppState>, server_id: String) -> Result<(), String> {
    state.require_server(&server_id)?;
    state.event_hub.subscribe_apps(&server_id);
    state.event_hub.replay_apps(&server_id);
    Ok(())
}

#[tauri::command]
pub fn unsubscribe_apps(state: State<AppState>, server_id: String) {
    state.event_hub.unsubscribe_apps(&server_id);
}
