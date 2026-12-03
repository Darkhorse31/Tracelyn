use crate::insight::detect::validate_log_path;
use crate::insight::model::{InsightSetup, ServiceMap, SlowQueryRow, TraceDetail, TraceQuery, TraceSummary};
use crate::insight::store;
use crate::state::AppState;
use tauri::State;

fn store_err(err: impl ToString) -> String {
    err.to_string()
}

#[tauri::command]
pub fn list_traces(state: State<AppState>, query: TraceQuery) -> Result<Vec<TraceSummary>, String> {
    state.require_server(&query.server_id)?;
    if let Some(app_id) = &query.app_id {
        super::apps::require_app(&state, &query.server_id, app_id)?;
    }
    let guard = state.metrics.lock();
    store::list_traces(guard.connection(), &query).map_err(store_err)
}

#[tauri::command]
pub fn get_trace(state: State<AppState>, server_id: String, trace_id: String) -> Result<TraceDetail, String> {
    state.require_server(&server_id)?;
    let guard = state.metrics.lock();
    let trace = store::get_trace(guard.connection(), &server_id, &trace_id).map_err(store_err)?;
    if trace.spans.is_empty() && trace.logs.is_empty() {
        return Err("Trace does not belong to the selected server.".into());
    }
    Ok(trace)
}

#[tauri::command]
pub fn get_service_map(
    state: State<AppState>,
    server_id: String,
    start_ms: i64,
    end_ms: i64,
) -> Result<ServiceMap, String> {
    state.require_server(&server_id)?;
    let guard = state.metrics.lock();
    store::service_map(guard.connection(), &server_id, start_ms, end_ms).map_err(store_err)
}

#[tauri::command]
pub fn list_error_issues(
    state: State<AppState>,
    server_id: String,
    app_id: Option<String>,
) -> Result<Vec<crate::insight::model::ErrorIssue>, String> {
    state.require_server(&server_id)?;
    if let Some(app_id) = &app_id {
        super::apps::require_app(&state, &server_id, app_id)?;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let guard = state.metrics.lock();
    store::list_errors(guard.connection(), &server_id, app_id.as_deref(), now).map_err(store_err)
}

#[tauri::command]
pub fn set_error_issue_state(
    state: State<AppState>,
    server_id: String,
    fingerprint: String,
    issue_state: String,
) -> Result<(), String> {
    if !matches!(issue_state.as_str(), "open" | "resolved" | "ignored") {
        return Err("State must be open, resolved, or ignored".into());
    }
    let config = state.config.lock();
    config.get_server(&server_id).map_err(store_err)?;
    let guard = state.metrics.lock();
    let found = store::set_error_state(guard.connection(), &server_id, &fingerprint, &issue_state).map_err(store_err)?;
    if !found {
        return Err("Error issue does not belong to the selected server.".into());
    }
    Ok(())
}

#[tauri::command]
pub fn list_slow_queries(
    state: State<AppState>,
    server_id: String,
    engine: Option<String>,
) -> Result<Vec<SlowQueryRow>, String> {
    state.require_server(&server_id)?;
    let guard = state.metrics.lock();
    store::list_slow(guard.connection(), &server_id, engine.as_deref()).map_err(store_err)
}

#[tauri::command]
pub fn get_insight_setup(state: State<AppState>, server_id: String) -> Result<InsightSetup, String> {
    state.require_server(&server_id)?;
    let guard = state.metrics.lock();
    store::setup(guard.connection(), &server_id).map_err(store_err)
}

#[tauri::command]
pub fn set_otel_paths(
    state: State<AppState>,
    server_id: String,
    app_id: String,
    paths: Vec<String>,
) -> Result<(), String> {
    save_otel_paths(&state, &server_id, &app_id, paths)
}

pub(super) fn save_otel_paths(state: &AppState, server_id: &str, app_id: &str, paths: Vec<String>) -> Result<(), String> {
    let config = state.config.lock();
    config.get_server(server_id).map_err(store_err)?;
    // The global Traces page saves server-wide paths with an empty app ID.
    if !app_id.is_empty() {
        super::apps::require_app(state, server_id, app_id)?;
    }
    if paths.len() > 64 {
        return Err("Choose up to 64 OpenTelemetry paths per application or server.".into());
    }
    let mut unique = Vec::new();
    for path in paths {
        validate_log_path(&path)?;
        if !unique.contains(&path) {
            unique.push(path);
        }
    }
    let guard = state.metrics.lock();
    store::set_otel_paths(guard.connection(), server_id, app_id, &unique).map_err(store_err)
}

#[tauri::command]
pub fn set_slowlog_path(
    state: State<AppState>,
    server_id: String,
    engine: String,
    path: String,
) -> Result<(), String> {
    if !matches!(engine.as_str(), "mysql" | "postgres" | "mongo") {
        return Err("Engine must be mysql, postgres, or mongo".into());
    }
    let config = state.config.lock();
    config.get_server(&server_id).map_err(store_err)?;
    let guard = state.metrics.lock();
    if path.trim().is_empty() {
        return store::clear_slow_path(guard.connection(), &server_id, &engine).map_err(store_err);
    }
    validate_log_path(&path)?;
    store::set_slow_path(guard.connection(), &server_id, &engine, &path).map_err(store_err)
}
