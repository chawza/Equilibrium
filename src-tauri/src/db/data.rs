use std::collections::{HashMap, HashSet};

use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::commands::validation;

// ── Snapshot types (one row per table) ────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BudgetRow {
    pub id: i32,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecordRow {
    pub id: i32,
    pub budget_id: i32,
    #[serde(rename = "type")]
    pub record_type: String,
    pub emoji: String,
    pub label: String,
    pub amount: i32,
    pub notes: Option<String>,
    pub is_adjustment: bool,
    pub is_done: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TagRow {
    pub id: i32,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecordTagRow {
    pub record_id: i32,
    pub tag_id: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DataSnapshot {
    pub budgets: Vec<BudgetRow>,
    pub records: Vec<RecordRow>,
    pub tags: Vec<TagRow>,
    pub record_tags: Vec<RecordTagRow>,
}

// ── Repository functions ───────────────────────────────────────────────────────

/// Dump all four tables into a `DataSnapshot`.
pub fn dump(conn: &Connection) -> Result<DataSnapshot> {
    let budgets: Vec<BudgetRow> = {
        let mut stmt = conn
            .prepare("SELECT id, name, start_date, end_date, status, notes, created_at FROM budgets")?;
        let rows = stmt
            .query_map([], |row| {
                Ok(BudgetRow {
                    id: row.get::<_, i64>(0)? as i32,
                    name: row.get(1)?,
                    start_date: row.get(2)?,
                    end_date: row.get(3)?,
                    status: row.get(4)?,
                    notes: row.get(5)?,
                    created_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        rows
    };

    let records: Vec<RecordRow> = {
        let mut stmt = conn.prepare(
            "SELECT id, budget_id, type, emoji, label, amount, notes, is_adjustment, is_done, created_at \
             FROM records",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok(RecordRow {
                    id: row.get::<_, i64>(0)? as i32,
                    budget_id: row.get::<_, i64>(1)? as i32,
                    record_type: row.get(2)?,
                    emoji: row.get(3)?,
                    label: row.get(4)?,
                    amount: row.get::<_, i64>(5)? as i32,
                    notes: row.get(6)?,
                    is_adjustment: row.get::<_, bool>(7)?,
                    is_done: row.get(8)?,
                    created_at: row.get(9)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        rows
    };

    let tags: Vec<TagRow> = {
        let mut stmt = conn.prepare("SELECT id, name, color FROM tags")?;
        let rows = stmt
            .query_map([], |row| {
                Ok(TagRow {
                    id: row.get::<_, i64>(0)? as i32,
                    name: row.get(1)?,
                    color: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        rows
    };

    let record_tags: Vec<RecordTagRow> = {
        let mut stmt = conn.prepare("SELECT record_id, tag_id FROM record_tags")?;
        let rows = stmt
            .query_map([], |row| {
                Ok(RecordTagRow {
                    record_id: row.get::<_, i64>(0)? as i32,
                    tag_id: row.get::<_, i64>(1)? as i32,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        rows
    };

    Ok(DataSnapshot {
        budgets,
        records,
        tags,
        record_tags,
    })
}

// ── CSV export types & helpers ─────────────────────────────────────────────────

/// One row in the flattened CSV export: one per record, plus one for each budget
/// without records (`type`, `label` and `amount` are empty there).
///
/// The first nine columns match the import template. New columns go at the end.
#[derive(Debug, Serialize)]
pub struct CsvRecordRow {
    pub budget: String,
    pub budget_start: String, // budget start_date ("2026-06-01")
    pub budget_end: String,   // budget end_date   ("2026-06-30")
    #[serde(rename = "type")]
    pub record_type: String,  // "inflow" | "outflow"
    pub emoji: String,
    pub label: String,
    pub amount: Option<i32>,
    pub tags: String,         // tag names joined with ";" (see `join_tags`), or "" if none
    pub notes: String,        // empty string when NULL
    pub is_adjustment: bool,
    pub budget_status: String,
    pub budget_notes: String, // only on the budget's first row, to keep the sheet readable
    pub budget_id: i32,       // keeps budgets with the same name apart
    pub is_done: bool,
}

/// Join tag names with ";". A ";" or "\" inside a name is written as "\;" or "\\".
fn join_tags(names: &[String]) -> String {
    let escaped: Vec<String> = names
        .iter()
        .map(|name| name.replace('\\', "\\\\").replace(';', "\\;"))
        .collect();
    escaped.join(";")
}

/// Undo `join_tags` and normalize the names for import. A "\" before any other
/// character is kept, so files from before the escaping read the same.
fn split_tags(cell: &str) -> Vec<String> {
    let mut names = vec![String::new()];
    let mut characters = cell.chars().peekable();
    while let Some(character) = characters.next() {
        let next_escaped = match characters.peek() {
            Some(&next) if character == '\\' && (next == ';' || next == '\\') => Some(next),
            _ => None,
        };
        if let Some(escaped) = next_escaped {
            names.last_mut().unwrap().push(escaped);
            characters.next();
        } else if character == ';' {
            names.push(String::new());
        } else {
            names.last_mut().unwrap().push(character);
        }
    }
    normalize_tags(&names)
}

fn normalize_tags(names: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    names
        .iter()
        .map(|name| name.trim().to_lowercase())
        .filter(|name| !name.is_empty() && seen.insert(name.clone()))
        .collect()
}

/// Build the flat CSV rows, ordered by budget and then by record creation order.
pub fn dump_csv_rows(conn: &Connection) -> Result<Vec<CsvRecordRow>> {
    let mut tags_by_record: std::collections::HashMap<i32, Vec<String>> =
        std::collections::HashMap::new();
    let mut tags_stmt = conn.prepare(
        "SELECT rt.record_id, t.name FROM record_tags rt JOIN tags t ON rt.tag_id = t.id \
         ORDER BY t.id",
    )?;
    let tag_rows = tags_stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    for tag_row in tag_rows {
        let (record_id, name): (i32, String) = tag_row?;
        tags_by_record.entry(record_id).or_default().push(name);
    }

    let mut stmt = conn.prepare(
        "SELECT b.id, b.name, b.start_date, b.end_date, b.status, COALESCE(b.notes, ''), \
                r.id, COALESCE(r.type, ''), COALESCE(r.emoji, ''), COALESCE(r.label, ''), \
                r.amount, COALESCE(r.notes, ''), COALESCE(r.is_adjustment, 0), \
                COALESCE(r.is_done, 0) \
         FROM budgets b \
         LEFT JOIN records r ON r.budget_id = b.id \
         ORDER BY b.id, r.id",
    )?;
    let mut previous_budget: Option<i32> = None;
    let rows = stmt.query_map([], |row| {
        let budget_id: i32 = row.get(0)?;
        let is_first_row = previous_budget.replace(budget_id) != Some(budget_id);
        let record_id: Option<i32> = row.get(6)?;
        let tags = record_id.and_then(|id| tags_by_record.get(&id));
        Ok(CsvRecordRow {
            budget: row.get(1)?,
            budget_start: row.get(2)?,
            budget_end: row.get(3)?,
            record_type: row.get(7)?,
            emoji: row.get(8)?,
            label: row.get(9)?,
            amount: row.get(10)?,
            tags: tags.map(|names| join_tags(names)).unwrap_or_default(),
            notes: row.get(11)?,
            is_adjustment: row.get(12)?,
            budget_status: row.get(4)?,
            budget_notes: if is_first_row { row.get(5)? } else { String::new() },
            budget_id,
            is_done: row.get(13)?,
        })
    })?;
    rows.collect()
}

/// Write the rows as CSV text, headers first.
pub fn csv_bytes(rows: &[CsvRecordRow]) -> std::result::Result<Vec<u8>, String> {
    let mut writer = csv::Writer::from_writer(vec![]);
    for row in rows {
        writer.serialize(row).map_err(|e| e.to_string())?;
    }
    writer.into_inner().map_err(|e| e.to_string())
}

// ── CSV import types ──────────────────────────────────────────────────────────

/// A single record parsed from an import CSV row.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CsvImportRecord {
    pub emoji: String,
    pub label: String,
    #[serde(rename = "type")]
    pub record_type: String,  // "inflow" | "outflow"
    pub amount: i32,
    pub tags: Vec<String>,    // already split on ";"
    pub notes: Option<String>,
    /// As exported. False when the file has no such column.
    pub is_adjustment: bool,
    /// As exported. False when the file has no such column.
    pub is_done: bool,
}

impl CsvImportRecord {
    fn validate(&self) -> std::result::Result<(), String> {
        if self.record_type != "inflow" && self.record_type != "outflow" {
            return Err(format!(
                "invalid type '{}' (must be 'inflow' or 'outflow')",
                self.record_type
            ));
        }
        validation::validate_record_label(&self.label)?;
        validation::validate_emoji(&self.emoji)?;
        validation::validate_amount(self.amount)?;
        validation::validate_notes(self.notes.as_deref())?;
        for tag_name in &self.tags {
            validation::validate_tag_name(tag_name)?;
        }
        Ok(())
    }
}

/// A group of import records destined for one budget.
///
/// `is_new` is true when no existing budget matches; otherwise `existing_budget_id` is
/// the budget the records are added to. Dates, status and notes are only used for a new
/// budget: an existing one keeps its own.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CsvImportGroup {
    pub budget: String,
    pub is_new: bool,
    pub existing_budget_id: Option<i32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
    pub records: Vec<CsvImportRecord>,
}

/// Returned by `parse_csv_preview` — the groups the user reviews before confirming.
/// `errors` contains row-level warnings for skipped rows (bad type, non-integer amount, etc.).
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CsvImportPreview {
    pub groups: Vec<CsvImportGroup>,
    pub errors: Vec<String>,
}

/// Returned by `import_groups` — summary of what was created.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub budgets_created: i32,
    pub records_imported: i32,
}

// ── CSV import: parse ─────────────────────────────────────────────────────────

/// Parse a CSV string (already read from disk) into a preview grouped by budget.
///
/// Applies the editor limits per row; skipped rows are reported in `preview.errors`.
/// Checks the DB to determine which budgets are new vs existing.
///
/// Files without the columns `is_adjustment`, `budget_status`, `budget_notes`,
/// `budget_id` and `is_done` (the template, and exports from older versions) are read as before.
pub fn parse_csv_preview(
    conn: &Connection,
    csv_text: &str,
) -> std::result::Result<CsvImportPreview, String> {
    let mut errors: Vec<String> = Vec::new();
    let mut parsed_budgets: Vec<ParsedBudget> = Vec::new(); // in file order

    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true) // tolerate rows with extra or missing trailing columns
        .from_reader(csv_text.as_bytes());

    let headers = rdr
        .headers()
        .map_err(|e| format!("Failed to read CSV headers: {e}"))?
        .clone();

    let find_col = |name: &str| -> Option<usize> {
        headers.iter().position(|h| h.trim() == name)
    };

    let budget_col      = find_col("budget");
    let budget_start_col = find_col("budget_start");
    let budget_end_col  = find_col("budget_end");
    let type_col        = find_col("type");
    let emoji_col       = find_col("emoji");
    let label_col       = find_col("label");
    let amount_col      = find_col("amount");
    let tags_col        = find_col("tags");
    let notes_col       = find_col("notes");
    let is_adjustment_col = find_col("is_adjustment");
    let budget_status_col = find_col("budget_status");
    let budget_notes_col  = find_col("budget_notes");
    let budget_id_col     = find_col("budget_id");
    let is_done_col       = find_col("is_done");

    // All of these are required.
    for (name, col) in [
        ("budget", budget_col),
        ("type", type_col),
        ("label", label_col),
        ("amount", amount_col),
    ] {
        if col.is_none() {
            errors.push(format!("Missing required column: '{name}'"));
        }
    }
    if !errors.is_empty() {
        return Ok(CsvImportPreview { groups: vec![], errors });
    }

    let budget_col = budget_col.unwrap();
    let type_col   = type_col.unwrap();
    let label_col  = label_col.unwrap();
    let amount_col = amount_col.unwrap();

    for (row_idx, result) in rdr.records().enumerate() {
        let row_number = row_idx + 2; // +1 header + 1-indexed
        let row_label = format!("Row {row_number}");
        let record = match result {
            Ok(r) => r,
            Err(e) => {
                errors.push(format!("{row_label}: CSV parse error — {e}, skipped"));
                continue;
            }
        };

        let get = |col: usize| -> String {
            record.get(col).unwrap_or("").trim().to_string()
        };

        let budget_name = get(budget_col);
        if let Err(reason) = validation::validate_budget_name(&budget_name) {
            errors.push(format!("{row_label}: {reason}, skipped"));
            continue;
        }

        let budget_start = budget_start_col.map(|c| get(c)).filter(|s| !s.is_empty());
        let budget_end = budget_end_col.map(|c| get(c)).filter(|s| !s.is_empty());
        let file_id = budget_id_col.map(|c| get(c)).filter(|s| !s.is_empty());
        let status = budget_status_col.map(|c| get(c)).filter(|s| !s.is_empty());
        // Not trimmed: leading spaces mean something in Markdown.
        let budget_notes = budget_notes_col
            .and_then(|c| record.get(c))
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string);

        let record_type = get(type_col);
        // An exported budget without records: a row with dates but no record.
        let is_budget_only = record_type.is_empty()
            && get(label_col).is_empty()
            && get(amount_col).is_empty()
            && budget_start.is_some()
            && budget_end.is_some();
        let row_budget = ParsedBudget {
            name: budget_name,
            file_id,
            start_date: budget_start,
            end_date: budget_end,
            status,
            rows: Vec::new(),
        };
        let mut budget_row = ParsedBudgetRow {
            number: row_number,
            notes: budget_notes,
            record: None,
        };
        if is_budget_only {
            find_or_add_budget(&mut parsed_budgets, row_budget)
                .rows
                .push(budget_row);
            continue;
        }

        let label = get(label_col);

        let amount_str = get(amount_col);
        let amount = match amount_str.parse::<i64>() {
            Ok(amount) if i32::try_from(amount).is_ok() => amount as i32,
            Ok(_) => {
                errors.push(format!("{row_label}: amount out of range, skipped"));
                continue;
            }
            Err(_) => {
                errors.push(format!(
                    "{row_label}: invalid amount '{amount_str}' (must be a whole number), skipped"
                ));
                continue;
            }
        };

        let emoji = emoji_col
            .map(|c| get(c))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "📝".to_string());

        let tags = split_tags(&tags_col.map(|c| get(c)).unwrap_or_default());

        let notes: Option<String> = notes_col
            .map(|c| get(c))
            .filter(|s| !s.is_empty());

        let is_adjustment =
            is_adjustment_col.is_some_and(|c| get(c).eq_ignore_ascii_case("true"));
        let is_done = is_done_col.is_some_and(|c| get(c).eq_ignore_ascii_case("true"));

        let import_record = CsvImportRecord {
            emoji,
            label,
            record_type,
            amount,
            tags,
            notes,
            is_adjustment,
            is_done,
        };
        if let Err(reason) = import_record.validate() {
            errors.push(format!("{row_label}: {reason}, skipped"));
            continue;
        }
        budget_row.record = Some(import_record);
        find_or_add_budget(&mut parsed_budgets, row_budget)
            .rows
            .push(budget_row);
    }

    let mut groups: Vec<CsvImportGroup> = Vec::new();
    let mut matched_ids: Vec<i32> = Vec::new();
    for parsed in parsed_budgets {
        let name = parsed.name.clone();
        let row_count = parsed.rows.len();
        match into_import_group(conn, parsed, &matched_ids, &mut errors) {
            Ok(Some(group)) => {
                matched_ids.extend(group.existing_budget_id);
                groups.push(group);
            }
            Ok(None) => {}
            // One message per row, because the preview counts them as skipped rows.
            Err(reason) => errors.extend(
                std::iter::repeat_n(format!("Budget '{name}': {reason}, skipped"), row_count),
            ),
        }
    }

    Ok(CsvImportPreview { groups, errors })
}

/// A budget as it stands in the file, before it is compared with the database.
struct ParsedBudget {
    name: String,
    /// `budget_id` in the file. Only tells budgets in the same file apart: the
    /// database being imported into may use that id for another budget.
    file_id: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
    status: Option<String>,
    rows: Vec<ParsedBudgetRow>,
}

struct ParsedBudgetRow {
    number: usize,
    notes: Option<String>,
    record: Option<CsvImportRecord>,
}

/// The entry this row belongs to. Rows belong together when name and `budget_id`
/// match; a row without an id joins the first budget with its name.
fn find_or_add_budget(budgets: &mut Vec<ParsedBudget>, row: ParsedBudget) -> &mut ParsedBudget {
    let position = budgets.iter().position(|budget| {
        budget.name == row.name && (row.file_id.is_none() || budget.file_id == row.file_id)
    });
    match position {
        Some(index) => {
            let budget = &mut budgets[index];
            budget.status = budget.status.take().or(row.status);
            budget
        }
        None => {
            budgets.push(row);
            budgets.last_mut().unwrap()
        }
    }
}

/// Decide whether a parsed budget is new, and check the fields a new budget needs.
fn into_import_group(
    conn: &Connection,
    mut parsed: ParsedBudget,
    matched_ids: &[i32],
    errors: &mut Vec<String>,
) -> std::result::Result<Option<CsvImportGroup>, String> {
    let start_date = parsed.start_date.as_deref().map(|date| normalize_date(conn, date));
    let end_date = parsed.end_date.as_deref().map(|date| normalize_date(conn, date));

    let existing_budget_id = find_existing_budget(
        conn,
        &parsed.name,
        start_date.clone().flatten().as_deref(),
        end_date.clone().flatten().as_deref(),
        parsed.file_id.is_some(),
        matched_ids,
    )
    .map_err(|e| e.to_string())?;

    let mut status = None;
    if existing_budget_id.is_none() {
        if start_date == Some(None) || end_date == Some(None) {
            return Err("dates must look like 2026-08-31".to_string());
        }
        if let (Some(start), Some(end)) = (&start_date, &end_date) {
            if start > end {
                return Err("the end date is before the start date".to_string());
            }
        }
        status = parsed.status.as_deref().map(parse_status).transpose()?;
        parsed.rows.retain(|row| {
            if let Err(reason) = validation::validate_notes(row.notes.as_deref()) {
                errors.push(format!("Row {}: {reason} (budget notes), skipped", row.number));
                return false;
            }
            true
        });
    }

    if parsed.rows.is_empty() {
        return Ok(None);
    }

    // The export puts the note on one row, which may have moved if it was sorted.
    let mut rows = parsed.rows;
    let notes = rows.iter_mut().find_map(|row| row.notes.take());
    Ok(Some(CsvImportGroup {
        budget: parsed.name,
        is_new: existing_budget_id.is_none(),
        existing_budget_id,
        start_date: start_date.flatten(),
        end_date: end_date.flatten(),
        status,
        notes,
        records: rows.into_iter().filter_map(|row| row.record).collect(),
    }))
}

/// The budget to add records to, if there is one.
///
/// Budgets from a full export (`is_export`) must match on name and dates, so two
/// budgets with the same name stay apart. Hand-made files match on name alone.
fn find_existing_budget(
    conn: &Connection,
    name: &str,
    start_date: Option<&str>,
    end_date: Option<&str>,
    is_export: bool,
    matched_ids: &[i32],
) -> Result<Option<i32>> {
    let mut stmt = conn.prepare(
        "SELECT id, (start_date IS ?2 AND end_date IS ?3) AS same_dates FROM budgets \
         WHERE name = ?1 ORDER BY same_dates DESC, id",
    )?;
    let candidates = stmt
        .query_map(params![name, start_date, end_date], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<Vec<(i32, bool)>>>()?;
    Ok(candidates
        .into_iter()
        .find(|(id, same_dates)| !is_export || (*same_dates && !matched_ids.contains(id)))
        .map(|(id, _)| id))
}

/// "2026-8-1" → "2026-08-01". `None` when it is not a real date in that order.
fn normalize_date(conn: &Connection, text: &str) -> Option<String> {
    let parts: Vec<u32> = text.split('-').map(|part| part.parse().ok()).collect::<Option<_>>()?;
    let [year, month, day] = parts[..] else { return None };
    let date = format!("{year:04}-{month:02}-{day:02}");
    // SQLite turns an impossible date such as 2026-02-31 into another one, or NULL.
    let checked: Option<String> = conn
        .query_row("SELECT date(?1, '+0 days')", [&date], |row| row.get(0))
        .ok()?;
    (year >= 1000 && checked.as_deref() == Some(date.as_str())).then_some(date)
}

fn parse_status(text: &str) -> std::result::Result<String, String> {
    match text.to_lowercase().as_str() {
        status @ ("plan" | "active" | "closed") => Ok(status.to_string()),
        "review" => Ok("active".to_string()), // removed in migration 4
        _ => Err(format!("unknown status '{text}' (must be plan, active or closed)")),
    }
}

// ── CSV import: commit ────────────────────────────────────────────────────────

/// Palette cycled when auto-creating tags that don't exist yet.
const TAG_COLORS: &[&str] = &[
    "blue", "green", "amber", "red", "orange",
    "teal", "indigo", "purple", "pink", "gray",
];

/// Insert the accepted (user-approved) groups into the database in a single transaction.
///
/// Each group goes into the budget the preview matched it with, or into a new one.
/// Tags are auto-created if they don't exist yet, cycling through `TAG_COLORS`.
/// The whole operation is atomic — any failure rolls back all changes.
pub fn import_groups(
    conn: &Connection,
    groups: Vec<CsvImportGroup>,
) -> std::result::Result<ImportResult, String> {
    // Read the clock once for the whole import.
    let today = crate::db::budgets::local_today(conn);

    // Rolls back when dropped, so any error below undoes the whole import.
    let transaction = conn.unchecked_transaction().map_err(|e| e.to_string())?;

    let result = (|| -> std::result::Result<ImportResult, String> {
        let tags = crate::db::tags::list_tags(conn).map_err(|e| e.to_string())?;
        let mut tag_count = tags.len();
        let mut tag_map = HashMap::new();
        for tag in tags {
            let name = tag.name.trim().to_lowercase();
            if tag.name == name {
                tag_map.insert(name, tag.id);
            } else {
                tag_map.entry(name).or_insert(tag.id);
            }
        }
        let mut budgets_created = 0i32;
        let mut records_imported = 0i32;

        for group in groups {
            validation::validate_budget_name(&group.budget)?;
            let (budget_id, is_new) = match group.existing_budget_id {
                Some(id) => (id, false),
                None => {
                    validation::validate_notes(group.notes.as_deref())?;
                    let start = group.start_date.as_deref().unwrap_or("2000-01-01");
                    let end   = group.end_date.as_deref().unwrap_or("2000-12-31");
                    conn.execute(
                        "INSERT INTO budgets (name, start_date, end_date, status, notes) \
                         VALUES (?1, ?2, ?3, ?4, ?5)",
                        params![
                            group.budget,
                            start,
                            end,
                            group.status.as_deref().unwrap_or("plan"),
                            group.notes
                        ],
                    )
                    .map_err(|e| e.to_string())?;
                    budgets_created += 1;
                    (conn.last_insert_rowid() as i32, true)
                }
            };

            for mut record in group.records {
                record.tags = normalize_tags(&record.tags);
                record.validate()?;
                // Resolve or create each tag; collect their IDs.
                let mut tag_ids: Vec<i32> = Vec::new();
                for tag_name in &record.tags {
                    let tag_id = if let Some(&id) = tag_map.get(tag_name.as_str()) {
                        id
                    } else {
                        let color = TAG_COLORS[tag_count % TAG_COLORS.len()];
                        conn.execute(
                            "INSERT INTO tags (name, color) VALUES (?1, ?2)",
                            params![tag_name, color],
                        )
                        .map_err(|e| e.to_string())?;
                        let id = conn.last_insert_rowid() as i32;
                        tag_map.insert(tag_name.clone(), id);
                        tag_count += 1;
                        id
                    };
                    tag_ids.push(tag_id);
                }

                // A new budget gets its records as they were exported. A record added to
                // an existing budget that is active and past its end is an adjustment.
                let is_adjustment = record.is_adjustment
                    || (!is_new && crate::db::budgets::is_adjustment_on(conn, budget_id, &today));

                // Insert the record.
                conn.execute(
                    "INSERT INTO records \
                         (budget_id, type, emoji, label, amount, notes, is_adjustment, is_done) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![
                        budget_id,
                        record.record_type,
                        record.emoji,
                        record.label,
                        record.amount,
                        record.notes,
                        is_adjustment,
                        record.is_done
                    ],
                )
                .map_err(|e| e.to_string())?;
                let record_id = conn.last_insert_rowid() as i32;

                // Attach tags.
                for tag_id in tag_ids {
                    conn.execute(
                        "INSERT INTO record_tags (record_id, tag_id) VALUES (?1, ?2)",
                        params![record_id, tag_id],
                    )
                    .map_err(|e| e.to_string())?;
                }

                records_imported += 1;
            }
        }

        Ok(ImportResult { budgets_created, records_imported })
    })()?;

    transaction.commit().map_err(|e| e.to_string())?;
    Ok(result)
}

/// Delete all rows from all four tables in FK-safe order.
pub fn reset(conn: &Connection) -> Result<()> {
    let transaction = conn.unchecked_transaction()?;
    conn.execute_batch(
        "DELETE FROM record_tags;
         DELETE FROM records;
         DELETE FROM tags;
         DELETE FROM budgets;",
    )?;
    transaction.commit()
}

// ── Tests ──────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{budgets, tags, test_conn};

    fn populate(conn: &Connection) {
        let budget = budgets::create_budget(conn, "Budget 1", "2026-01-01", "2026-12-31", None).unwrap();
        budgets::create_record(conn, budget.id, "inflow", "💰", "Salary", 5_000_000, None).unwrap();
        let tag = tags::create_tag(conn, "Food", "green").unwrap();
        let groceries =
            budgets::create_record(conn, budget.id, "outflow", "🛒", "Groceries", 500_000, None)
                .unwrap();
        budgets::set_record_tags(conn, groceries.id, &[tag.id]).unwrap();
    }

    // ── dump ─────────────────────────────────────────────────────────────────

    #[test]
    fn dump_returns_correct_shape() {
        let conn = test_conn();
        populate(&conn);
        let snap = dump(&conn).unwrap();
        assert_eq!(snap.budgets.len(), 1);
        assert_eq!(snap.records.len(), 2);
        assert_eq!(snap.tags.len(), 1);
        assert_eq!(snap.record_tags.len(), 1);
    }

    #[test]
    fn dump_empty_db() {
        let conn = test_conn();
        let snap = dump(&conn).unwrap();
        assert!(snap.budgets.is_empty());
        assert!(snap.records.is_empty());
        assert!(snap.tags.is_empty());
        assert!(snap.record_tags.is_empty());
    }

    // ── reset ────────────────────────────────────────────────────────────────

    #[test]
    fn reset_empties_all_tables() {
        let conn = test_conn();
        populate(&conn);
        reset(&conn).unwrap();
        let snap = dump(&conn).unwrap();
        assert!(snap.budgets.is_empty());
        assert!(snap.records.is_empty());
        assert!(snap.tags.is_empty());
        assert!(snap.record_tags.is_empty());
    }

    // ── CSV round trip ────────────────────────────────────────────────────────

    fn export_text(conn: &Connection) -> String {
        String::from_utf8(csv_bytes(&dump_csv_rows(conn).unwrap()).unwrap()).unwrap()
    }

    /// Import everything in `csv_text` and return the row-level errors.
    fn import_text(conn: &Connection, csv_text: &str) -> Vec<String> {
        let preview = parse_csv_preview(conn, csv_text).unwrap();
        import_groups(conn, preview.groups).unwrap();
        preview.errors
    }

    fn budget_rows(conn: &Connection) -> Vec<(String, String, String, Option<String>)> {
        let rows = dump(conn).unwrap().budgets;
        rows.into_iter()
            .map(|budget| (budget.name, budget.start_date, budget.status, budget.notes))
            .collect()
    }

    #[test]
    fn export_imports_back_without_losing_anything() {
        let source = test_conn();
        let note = "  - indented\n# Plan, \"quoted\"; 日本 🎉\n";
        let create = |name: &str, start: &str, end: &str, status: &str, notes: Option<&str>| {
            let budget = budgets::create_budget(&source, name, start, end, notes).unwrap();
            source
                .execute("UPDATE budgets SET status = ?1 WHERE id = ?2", params![status, budget.id])
                .unwrap();
            budget.id
        };
        let january = create("Monthly", "2026-01-01", "2026-01-31", "closed", Some(note));
        let february = create("Monthly", "2026-02-01", "2026-02-28", "active", None);
        create("No records yet", "2026-03-01", "2026-03-31", "plan", Some("Only a note"));
        let add = |budget_id: i32, label: &str| {
            budgets::create_record(&source, budget_id, "outflow", "🛒", label, 1_000, Some("why"))
                .unwrap()
                .id
        };
        let tagged = add(january, "Tagged");
        add(january, "Second");
        add(february, "Other month");
        let odd_tag = tags::create_tag(&source, "food;drinks\\", "red").unwrap();
        let plain_tag = tags::create_tag(&source, "home", "blue").unwrap();
        budgets::set_record_tags(&source, tagged, &[odd_tag.id, plain_tag.id]).unwrap();
        source
            .execute("UPDATE records SET is_adjustment = (label = 'Second'), is_done = (label = 'Tagged')", [])
            .unwrap();

        let target = test_conn();
        let errors = import_text(&target, &export_text(&source));

        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(budget_rows(&target), budget_rows(&source));
        assert_eq!(export_text(&target), export_text(&source));
    }

    #[test]
    fn export_with_a_capitalized_tag_imports_every_record() {
        let source = test_conn();
        populate(&source);
        assert!(export_text(&source).contains(",Food,"));

        let target = test_conn();
        let errors = import_text(&target, &export_text(&source));

        assert!(errors.is_empty(), "{errors:?}");
        let snapshot = dump(&target).unwrap();
        assert_eq!(snapshot.records.len(), 2);
        assert_eq!(snapshot.tags.len(), 1);
        assert_eq!(snapshot.tags[0].name, "food");
        assert_eq!(snapshot.record_tags.len(), 1);
        assert_eq!(snapshot.record_tags[0].tag_id, snapshot.tags[0].id);
    }

    #[test]
    fn csv_tag_matching_prefers_lowercase_and_reuses_legacy_tags() {
        let conn = test_conn();
        let lower = tags::create_tag(&conn, "food", "green").unwrap();
        let capitalized = tags::create_tag(&conn, "Food", "red").unwrap();
        let legacy = tags::create_tag(&conn, "Épargne", "blue").unwrap();

        let errors = import_text(
            &conn,
            "budget,type,label,amount,tags\nB,outflow,Groceries,1,Food;food;FOOD;ÉPARGNE;épargne;New;NEW\n",
        );

        assert!(errors.is_empty(), "{errors:?}");
        let tags = tags::list_tags(&conn).unwrap();
        assert_eq!(tags.len(), 4);
        for (id, name, usage_count) in [
            (lower.id, "food", 1),
            (capitalized.id, "Food", 0),
            (legacy.id, "Épargne", 1),
        ] {
            let tag = tags.iter().find(|tag| tag.id == id).unwrap();
            assert_eq!(tag.name, name);
            assert_eq!(tag.usage_count, usage_count);
        }
        let new_tag = tags.iter().find(|tag| tag.name == "new").unwrap();
        assert_eq!(new_tag.usage_count, 1);
    }

    #[test]
    fn csv_preview_skips_each_row_over_an_editor_limit() {
        let conn = test_conn();
        let budget = "界".repeat(200);
        let label = "界".repeat(200);
        let emoji = "🛒".repeat(10);
        let tag = "界".repeat(50);
        let note = "界".repeat(2000);
        let csv = format!(
            "budget,type,label,amount,emoji,tags,notes\n\
             {budget}界,inflow,Pay,1,,,\n\
             B,inflow,{label}界,1,,,\n\
             B,inflow,Pay,2147483647,,,\n\
             B,inflow,Pay,1,{emoji}🛒,,\n\
             B,inflow,Pay,1,,{tag}界,\n\
             B,inflow,Pay,1,,{},\n\
             B,inflow,Pay,1,,,{note}界\n\
             {budget},inflow,{label},2147483646,{emoji},{tag},{note}\n",
            "İ".repeat(26),
        );

        let preview = parse_csv_preview(&conn, &csv).unwrap();

        assert_eq!(
            preview.errors,
            [
                "Row 2: Budget name must be 200 characters or fewer, skipped",
                "Row 3: Record label must be 200 characters or fewer, skipped",
                "Row 4: Amount exceeds maximum allowed value (2147483646), skipped",
                "Row 5: Emoji must be 10 characters or fewer, skipped",
                "Row 6: Tag name must be 50 characters or fewer, skipped",
                "Row 7: Tag name must be 50 characters or fewer, skipped",
                "Row 8: Notes must be 2000 characters or fewer, skipped",
            ],
        );
        let imported = import_groups(&conn, preview.groups).unwrap();
        assert_eq!(imported.records_imported, 1);
        assert_eq!(imported.budgets_created, 1);
    }

    #[test]
    fn overlong_budget_notes_only_skip_their_own_rows_for_new_budgets() {
        let conn = test_conn();
        budgets::create_budget(&conn, "Existing", "2026-01-01", "2026-01-31", Some("Mine"))
            .unwrap();
        let note = "界".repeat(2000);
        let csv = format!(
            "budget,budget_start,budget_end,type,label,amount,budget_notes\n\
             New,2026-01-01,2026-01-31,inflow,Skip,1,{note}界\n\
             New,2026-01-01,2026-01-31,inflow,Keep,1,{note}\n\
             Existing,2026-01-01,2026-01-31,inflow,Also keep,1,{note}界\n\
             Empty,2026-01-01,2026-01-31,,,,{note}界\n"
        );

        let errors = import_text(&conn, &csv);

        assert_eq!(
            errors,
            [
                "Row 2: Notes must be 2000 characters or fewer (budget notes), skipped",
                "Row 5: Notes must be 2000 characters or fewer (budget notes), skipped",
            ],
        );
        let snapshot = dump(&conn).unwrap();
        assert_eq!(snapshot.budgets.len(), 2);
        for (name, expected_note) in [("Existing", "Mine"), ("New", note.as_str())] {
            let budget = snapshot.budgets.iter().find(|budget| budget.name == name).unwrap();
            assert_eq!(budget.notes.as_deref(), Some(expected_note));
        }
        let mut labels: Vec<_> = snapshot
            .records
            .iter()
            .map(|record| record.label.as_str())
            .collect();
        labels.sort_unstable();
        assert_eq!(labels, ["Also keep", "Keep"]);
    }

    #[test]
    fn csv_confirmation_revalidates_limits_and_rolls_back() {
        let conn = test_conn();
        let mut preview = parse_csv_preview(
            &conn,
            "budget,type,label,amount,tags\nB,inflow,Pay,1,pay\nB,outflow,Bill,2,bill\n",
        )
        .unwrap();
        preview.groups[0].records[1].amount = i32::MAX;

        let error = import_groups(&conn, preview.groups).unwrap_err();

        assert_eq!(error, "Amount exceeds maximum allowed value (2147483646)");
        let snapshot = dump(&conn).unwrap();
        assert!(snapshot.budgets.is_empty());
        assert!(snapshot.records.is_empty());
        assert!(snapshot.tags.is_empty());
        assert!(snapshot.record_tags.is_empty());
    }

    #[test]
    fn budget_note_is_exported_once() {
        let conn = test_conn();
        let budget =
            budgets::create_budget(&conn, "B", "2026-01-01", "2026-01-31", Some("Note")).unwrap();
        for label in ["One", "Two"] {
            budgets::create_record(&conn, budget.id, "inflow", "💰", label, 1, None).unwrap();
        }
        let notes: Vec<String> =
            dump_csv_rows(&conn).unwrap().into_iter().map(|row| row.budget_notes).collect();
        assert_eq!(notes, ["Note", ""]);
    }

    #[test]
    fn older_export_still_imports() {
        let conn = test_conn();
        let errors = import_text(
            &conn,
            "budget,budget_start,budget_end,type,emoji,label,amount,tags,notes,is_adjustment\n\
             August 2026,2026-08-01,2026-08-31,outflow,🛒,Groceries,450000,food;a\\b,Weekly,false\n",
        );
        assert!(errors.is_empty(), "{errors:?}");
        let expected = ("August 2026".into(), "2026-08-01".into(), "plan".into(), None);
        assert_eq!(budget_rows(&conn), [expected]);
        let tag_names: Vec<String> =
            dump(&conn).unwrap().tags.into_iter().map(|tag| tag.name).collect();
        assert_eq!(tag_names, ["food", "a\\b"]);
    }

    #[test]
    fn template_columns_still_import() {
        let conn = test_conn();
        let errors = import_text(
            &conn,
            "budget,budget_start,budget_end,type,emoji,label,amount,tags,notes\n\
             August 2026,2026-8-1,2026-08-31,inflow,💼,Salary,8500000,salary,\n",
        );
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(budget_rows(&conn)[0].1, "2026-08-01", "the date is stored in full");
    }

    #[test]
    fn import_into_an_existing_budget_keeps_its_status_and_note() {
        let conn = test_conn();
        budgets::create_budget(&conn, "B", "2026-01-01", "2026-01-31", Some("Mine")).unwrap();
        import_text(
            &conn,
            "budget,budget_start,budget_end,type,label,amount,budget_status,budget_notes,budget_id\n\
             B,2026-01-01,2026-01-31,inflow,Pay,1,closed,Theirs,9\n",
        );
        let expected = ("B".into(), "2026-01-01".into(), "plan".into(), Some("Mine".into()));
        assert_eq!(budget_rows(&conn), [expected]);
        assert_eq!(dump(&conn).unwrap().records.len(), 1);
    }

    #[test]
    fn rows_without_dates_join_an_existing_budget_by_name() {
        let conn = test_conn();
        budgets::create_budget(&conn, "B", "2026-01-01", "2026-01-31", None).unwrap();
        import_text(&conn, "budget,type,label,amount\nB,inflow,Pay,1\n");
        assert_eq!(budget_rows(&conn).len(), 1);
    }

    #[test]
    fn new_budget_with_bad_dates_or_status_is_refused() {
        let conn = test_conn();
        let errors = import_text(
            &conn,
            "budget,budget_start,budget_end,type,label,amount,budget_status\n\
             Spreadsheet date,1/8/2026,31/8/2026,inflow,Pay,1,plan\n\
             No such day,2026-02-01,2026-02-31,inflow,Pay,1,plan\n\
             Backwards,2026-03-31,2026-03-01,inflow,Pay,1,plan\n\
             Odd status,2026-04-01,2026-04-30,inflow,Pay,1,done\n",
        );
        assert_eq!(errors.len(), 4, "{errors:?}");
        assert!(budget_rows(&conn).is_empty());
    }

    // ── dump_csv_rows ─────────────────────────────────────────────────────────

    #[test]
    fn csv_rows_correct_count_and_shape() {
        let conn = test_conn();
        populate(&conn);
        let rows = dump_csv_rows(&conn).unwrap();
        // populate() creates 2 records (Salary + Groceries)
        assert_eq!(rows.len(), 2);

        let salary = rows.iter().find(|r| r.record_type == "inflow").unwrap();
        assert_eq!(salary.budget, "Budget 1");
        assert_eq!(salary.budget_start, "2026-01-01");
        assert_eq!(salary.budget_end, "2026-12-31");
        assert_eq!(salary.emoji, "💰");
        assert_eq!(salary.label, "Salary");
        assert_eq!(salary.amount, Some(5_000_000));
        assert_eq!(salary.tags, ""); // no tags on salary

        let groceries = rows.iter().find(|r| r.record_type == "outflow").unwrap();
        assert_eq!(groceries.label, "Groceries");
        assert_eq!(groceries.tags, "Food"); // exactly one tag, no semicolons
        assert_eq!(groceries.amount, Some(500_000));
    }

    #[test]
    fn csv_rows_semicolon_joins_multiple_tags() {
        let conn = test_conn();
        let budget = budgets::create_budget(&conn, "B", "2026-01-01", "2026-12-31", None).unwrap();
        let r =
            budgets::create_record(&conn, budget.id, "outflow", "🛒", "Item", 1_000, None).unwrap();
        let t1 = tags::create_tag(&conn, "Alpha", "red").unwrap();
        let t2 = tags::create_tag(&conn, "Beta", "blue").unwrap();
        budgets::set_record_tags(&conn, r.id, &[t1.id, t2.id]).unwrap();

        let rows = dump_csv_rows(&conn).unwrap();
        assert_eq!(rows.len(), 1);
        // Tags may be in insertion order; both names must appear semicolon-separated
        let tags = &rows[0].tags;
        assert!(tags.contains(';'), "expected semicolon separator, got: {tags}");
        assert!(tags.contains("Alpha"), "missing Alpha in: {tags}");
        assert!(tags.contains("Beta"), "missing Beta in: {tags}");
    }

    // ── locked database ───────────────────────────────────────────────────────

    /// A write that fails because another process holds the database must not
    /// leave a transaction open: later edits would look saved and vanish on quit.
    #[test]
    fn writes_after_a_locked_database_are_still_saved() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("live.db");
        let conn = crate::db::init(&db_path).unwrap();
        populate(&conn);
        conn.busy_timeout(std::time::Duration::ZERO).unwrap();
        let other = Connection::open(&db_path).unwrap();
        let preview =
            parse_csv_preview(&conn, "budget,type,label,amount\nImported,inflow,Pay,1\n").unwrap();

        other.execute_batch("BEGIN IMMEDIATE;").unwrap();
        assert!(reset(&conn).is_err());
        assert!(budgets::set_record_tags(&conn, 1, &[1]).is_err());
        assert!(budgets::duplicate_budget(&conn, 1, "Copy", "2026-02-01", "2026-02-28").is_err());
        assert!(import_groups(&conn, preview.groups).is_err());
        assert!(conn.is_autocommit(), "no transaction may stay open");
        other.execute_batch("ROLLBACK;").unwrap();

        budgets::create_budget(&conn, "Saved after", "2026-03-01", "2026-03-31", None).unwrap();
        let saved: i32 = other
            .query_row("SELECT count(*) FROM budgets", [], |row| row.get(0))
            .unwrap();
        assert_eq!(saved, 2, "another connection sees the new budget");
    }
}
