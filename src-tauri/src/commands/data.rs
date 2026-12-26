use std::path::{Path, PathBuf};
use tauri::{Manager, State};

use crate::db::{self, DbState};

type CmdResult<T> = std::result::Result<T, String>;

// ── Restore outcome (surfaced via take_restore_status on next launch) ─────────

/// Returned by `take_restore_status` once per restore attempt.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
pub struct RestoreOutcome {
    pub ok: bool,
    pub message: String,
}

// ── Helpers ────────────────────────────────────────────────────────────────────

fn resolved_db(app: &tauri::AppHandle) -> CmdResult<(PathBuf, db::DbMode)> {
    Ok(db::resolve_db_path(&app_data_dir(app)?))
}

fn db_path(app: &tauri::AppHandle) -> CmdResult<PathBuf> {
    resolved_db(app).map(|(path, _)| path)
}

fn app_data_dir(app: &tauri::AppHandle) -> CmdResult<PathBuf> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

// ── Commands ───────────────────────────────────────────────────────────────────

/// Build/database mode of the running app, for the debug indicator.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeInfo {
    /// "production" | "dev" | "custom"
    pub mode: String,
    pub db_path: String,
}

#[tauri::command]
#[specta::specta]
pub fn get_runtime_info(app: tauri::AppHandle) -> CmdResult<RuntimeInfo> {
    let (path, mode) = resolved_db(&app)?;
    Ok(RuntimeInfo {
        mode: mode.as_str().to_string(),
        db_path: path.to_string_lossy().into_owned(),
    })
}

/// Return the on-disk path of the SQLite database file.
#[tauri::command]
#[specta::specta]
pub fn get_db_path(app: tauri::AppHandle) -> CmdResult<String> {
    db_path(&app).map(|p| p.to_string_lossy().into_owned())
}

/// Dump all records to a CSV file at `path`.
///
/// Columns: budget, budget_start, budget_end, type, emoji, label, amount, tags (semicolon-joined),
/// notes, is_adjustment.  The column order matches the import template so exports round-trip
/// cleanly through the Import from CSV flow.
#[tauri::command]
#[specta::specta]
pub fn export_csv(state: State<'_, DbState>, path: String) -> CmdResult<()> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let rows = db::data::dump_csv_rows(&conn).map_err(|e| e.to_string())?;
    let mut wtr = csv::Writer::from_writer(vec![]);
    for row in &rows {
        wtr.serialize(row).map_err(|e| e.to_string())?;
    }
    let bytes = wtr.into_inner().map_err(|e| e.to_string())?;
    std::fs::write(&path, bytes).map_err(|e| e.to_string())
}

/// Write the CSV import template (header + two example rows) to `path`.
///
/// Column order: budget, budget_start, budget_end, type, emoji, label, amount, tags, notes.
/// (is_adjustment is omitted from the template — it's not needed for import.)
#[tauri::command]
#[specta::specta]
pub fn export_csv_template(path: String) -> CmdResult<()> {
    let content = "\
budget,budget_start,budget_end,type,emoji,label,amount,tags,notes\n\
August 2026,2026-08-01,2026-08-31,inflow,💼,Monthly Salary,8500000,salary,March paycheck\n\
August 2026,2026-08-01,2026-08-31,outflow,🛒,Groceries,450000,food;household,Weekly shop\n";
    std::fs::write(&path, content).map_err(|e| e.to_string())
}

/// Parse a CSV file and return a preview grouped by budget for the user to review.
///
/// The frontend renders the preview (accept/decline per record, inflow/outflow toggle)
/// and then passes the approved groups to `import_csv`.
#[tauri::command]
#[specta::specta]
pub fn preview_csv_import(
    state: State<'_, DbState>,
    path: String,
) -> CmdResult<db::data::CsvImportPreview> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let csv_text = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    db::data::parse_csv_preview(&conn, &csv_text)
}

/// Insert the user-approved CSV import groups into the database.
///
/// Each group maps to one budget (created if new). Records, tags, and record_tags
/// are created in a single atomic transaction — any failure rolls back all changes.
#[tauri::command]
#[specta::specta]
pub fn import_csv(
    state: State<'_, DbState>,
    groups: Vec<db::data::CsvImportGroup>,
) -> CmdResult<db::data::ImportResult> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::data::import_groups(&conn, groups)
}

/// Save a complete copy of the database to `dest`, as one `.db` file.
///
/// Refuses the live database file itself as the destination.
#[tauri::command]
#[specta::specta]
pub fn copy_db(
    app: tauri::AppHandle,
    state: State<'_, DbState>,
    dest: String,
) -> CmdResult<()> {
    let live_path = db_path(&app)?;
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::backup::backup_to(&conn, &live_path, Path::new(&dest))
}

/// Check a `.db` file as an Equilibrium backup, stage a copy of it, then restart
/// the app so the startup handler can swap it in before opening the live connection.
///
/// Returns `Err` immediately on any validation or I/O failure — no restart
/// occurs and the live database is untouched. On success this function diverges
/// (the process restarts) and the `Ok` arm is never reached by the caller.
#[tauri::command]
#[specta::specta]
pub fn stage_restore(app: tauri::AppHandle, src: String) -> CmdResult<()> {
    db::backup::stage_restore(&db_path(&app)?, Path::new(&src))?;
    tauri::process::restart(&app.env());
}

/// Return the outcome of the last restore, once. `None` on all later calls.
///
/// Call this from the frontend `onMount` to surface a post-restart toast.
#[tauri::command]
#[specta::specta]
pub fn take_restore_status(app: tauri::AppHandle) -> CmdResult<Option<RestoreOutcome>> {
    let outcome = db::backup::take_restore_outcome(&db_path(&app)?);
    Ok(outcome.map(|result| match result {
        Ok(message) => RestoreOutcome { ok: true, message },
        Err(reason) => RestoreOutcome {
            ok: false,
            message: format!("Restore failed: {reason}"),
        },
    }))
}

/// Permanently delete all budgets, records, tags, and record_tags.
#[tauri::command]
#[specta::specta]
pub fn reset_all_data(state: State<'_, DbState>) -> CmdResult<()> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::data::reset(&conn).map_err(|e| e.to_string())
}
