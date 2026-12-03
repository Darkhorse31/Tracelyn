use crate::diagnostics::DiagnosticEntry;
use crate::state::AppState;
use tauri::State;

#[tauri::command]
pub fn get_server_diagnostics(
    state: State<AppState>,
    infra: State<crate::infra::InfraState>,
    server_id: String,
) -> Result<Vec<DiagnosticEntry>, String> {
    state.require_server(&server_id)?;
    let mut rows = state.diagnostics_for_server(&server_id);
    rows.extend(infra.diagnostics(&server_id));
    Ok(rows)
}
