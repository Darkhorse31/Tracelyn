use crate::events::LogStreamSnapshot;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn subscribe_log_stream(
    state: State<AppState>,
    server_id: String,
    app_ids: Option<Vec<String>>,
    sources: Option<Vec<String>>,
) -> Result<(), String> {
    subscribe_scoped(&state, &server_id, app_ids.unwrap_or_default(), sources.unwrap_or_default())
}

pub(super) fn subscribe_scoped(state: &AppState, server_id: &str, app_ids: Vec<String>, sources: Vec<String>) -> Result<(), String> {
    state.require_server(server_id)?;
    if app_ids.len() > 128 || sources.len() > 128
        || sources.iter().any(|source| source.len() > 512 || source.chars().any(char::is_control))
    {
        return Err("Invalid log stream filters.".into());
    }
    for app_id in &app_ids {
        super::apps::require_app(state, server_id, app_id)?;
    }
    state.set_log_filter(server_id, app_ids, sources);
    state.event_hub.subscribe_log_stream(server_id);
    Ok(())
}

#[tauri::command]
pub fn set_log_paused(state: State<AppState>, server_id: String, paused: bool) -> Result<(), String> {
    state.require_server(&server_id)?;
    state.set_log_paused(&server_id, paused);
    Ok(())
}

#[tauri::command]
pub fn unsubscribe_log_stream(state: State<AppState>, server_id: String) {
    state.event_hub.unsubscribe_log_stream(&server_id);
}

#[tauri::command]
pub fn get_log_snapshot(state: State<AppState>, server_id: String) -> Result<Option<LogStreamSnapshot>, String> {
    state.require_server(&server_id)?;
    Ok(state
        .log_window(&server_id)
        .or_else(|| state.event_hub.last_log_snapshot(&server_id)))
}
