use crate::state::AppState;
use crate::webserver::{validate_rules, RouteRule};
use tauri::State;

#[tauri::command]
pub fn get_route_rules(state: State<AppState>, server_id: String) -> Result<Vec<RouteRule>, String> {
    let config = state.config.lock();
    config.get_server(&server_id).map_err(|error| error.to_string())?;
    Ok(config.route_rules(&server_id))
}

/// Persists rules; a connected server's pipeline picks them up within one second.
#[tauri::command]
pub fn set_route_rules(
    state: State<AppState>,
    server_id: String,
    rules: Vec<RouteRule>,
) -> Result<Vec<RouteRule>, String> {
    validate_rules(&rules)?;
    let mut config = state.config.lock();
    config
        .set_route_rules(&server_id, rules)
        .map_err(|e| e.to_string())?;
    config.save().map_err(|e| e.to_string())?;
    Ok(config.route_rules(&server_id))
}

#[tauri::command]
pub fn get_web_traffic_snapshot(
    state: State<AppState>,
    server_id: String,
) -> Result<Option<crate::events::payloads::WebTrafficEvent>, String> {
    state.require_server(&server_id)?;
    Ok(state.event_hub.last_web_snapshot(&server_id))
}

#[tauri::command]
pub fn get_apm_snapshot(
    state: State<AppState>,
    server_id: String,
) -> Result<Option<crate::events::payloads::ApmMetricsEvent>, String> {
    state.require_server(&server_id)?;
    Ok(state.event_hub.last_apm_snapshot(&server_id))
}
