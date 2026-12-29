use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use specta::Type;
use specta_typescript::Number;
use std::collections::HashMap;

// ── Command-facing structs (i32 IDs — specta forbids i64/u64) ─────────────────
// Totals are the exception: a sum of i32 amounts can pass i32::MAX, so they are i64
// and exported with `#[specta(type = Number)]`. JS numbers are exact up to 2^53.

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BudgetTag {
    pub id: i32,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BudgetRecord {
    pub id: i32,
    pub budget_id: i32,
    #[serde(rename = "type")]
    pub record_type: String, // "inflow" | "outflow"
    pub emoji: String,
    pub label: String,
    pub amount: i32,
    pub notes: Option<String>,
    /// True when this record was created while the parent budget was in "needs review"
    /// (active + strictly past end_date). Immutable — set once at creation.
    pub is_adjustment: bool,
    /// Ticked by the user once the money was sent or received. Shown on active budgets only.
    pub is_done: bool,
    pub tags: Vec<BudgetTag>,
}

/// Full budget with records. Returned by get_budget / create_budget / update_budget.
/// Only ever held in the store's `current` field (one budget at a time).
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BudgetDetail {
    pub id: i32,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub status: String, // "plan" | "active" | "closed"
    /// Optional markdown note attached to this budget. NULL in DB maps to None.
    pub notes: Option<String>,
    pub created_at: String,
    pub records: Vec<BudgetRecord>,
}

/// Lightweight summary returned by list_budgets. Totals precomputed in SQL.
/// No records — records only live in BudgetDetail for the one open budget.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BudgetSummary {
    pub id: i32,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub status: String,
    pub created_at: String,
    /// All records of the budget, inflow and outflow.
    pub record_count: i32,
    #[specta(type = Number)]
    pub total_inflow: i64,
    #[specta(type = Number)]
    pub total_outflow: i64,
    /// Outflow records not marked done yet, and their sum (i64: a sum can pass i32::MAX).
    pub open_outflow_count: i32,
    #[specta(type = Number)]
    pub open_outflow: i64,
}

// ── Stats structs ──────────────────────────────────────────────────────────────

/// Filter sent by the Stats page to get_stats_summary.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StatsFilter {
    /// AND-include: records must carry ALL of these tag ids.
    pub tag_ids: Vec<i32>,
    /// OR-exclude: records carrying ANY of these tag ids are dropped.
    pub exclude_tag_ids: Vec<i32>,
    /// None = both types | Some("inflow") | Some("outflow")
    pub record_type: Option<String>,
    /// None = every budget. Some = only records of these budgets.
    pub budget_ids: Option<Vec<i32>>,
}

/// What one tag adds up to in one budget. Returned by get_tag_budget_stats.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TagBudgetStat {
    pub budget_id: i32,
    #[specta(type = Number)]
    pub inflow: i64,
    #[specta(type = Number)]
    pub outflow: i64,
}

/// Aggregated stats for one tag within the filtered record set.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TagStat {
    pub tag_id: i32,
    pub tag_name: String,
    pub tag_color: String,
    #[specta(type = Number)]
    pub inflow: i64,
    #[specta(type = Number)]
    pub outflow: i64,
}

/// Full aggregated stats summary returned to the Stats page.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct StatsSummary {
    #[specta(type = Number)]
    pub total_inflow: i64,
    #[specta(type = Number)]
    pub total_outflow: i64,
    /// Number of records matching the filter.
    pub match_count: i32,
    /// Number of distinct budgets represented in the match set.
    pub match_budgets: i32,
    /// Inflow total keyed by budget lifecycle status.
    #[specta(type = HashMap<String, Number>)]
    pub inflow_by_status: HashMap<String, i64>,
    /// Outflow total keyed by budget lifecycle status.
    #[specta(type = HashMap<String, Number>)]
    pub outflow_by_status: HashMap<String, i64>,
    /// Per-tag breakdown of the FILTERED set, excluding the include-tags themselves
    /// (co-occurrence view). Includes a synthetic "misc" entry (tag_id=0) for untagged records.
    pub by_tag: Vec<TagStat>,
    /// Tags present on the BASE set (type + include, before exclude step).
    /// Drives the exclude-tag dropdown. Real tags only; no misc.
    pub base_tags: Vec<TagStat>,
}

/// A record row carrying its parent budget's name. Returned by list_records_by_tag.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TagRecord {
    pub id: i32,
    pub budget_id: i32,
    pub budget_name: String,
    #[serde(rename = "type")]
    pub record_type: String,
    pub emoji: String,
    pub label: String,
    pub amount: i32,
    pub is_adjustment: bool,
}

// ── Private DB helpers ─────────────────────────────────────────────────────────

fn load_tags_for_record(conn: &Connection, record_id: i32) -> Result<Vec<BudgetTag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.color
         FROM tags t
         JOIN record_tags rt ON t.id = rt.tag_id
         WHERE rt.record_id = ?1",
    )?;
    let tags = stmt
        .query_map(params![record_id], |row| {
            Ok(BudgetTag {
                id: row.get::<_, i64>(0)? as i32,
                name: row.get(1)?,
                color: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
    Ok(tags)
}

fn load_records_for_budget(conn: &Connection, budget_id: i32) -> Result<Vec<BudgetRecord>> {
    // Collect raw tuples first, then do nested tag queries once stmt is dropped.
    let raw_rows: Vec<(i32, i32, String, String, String, i32, Option<String>, bool, bool)> = {
        let mut stmt = conn.prepare(
            "SELECT id, budget_id, type, emoji, label, amount, notes, is_adjustment, is_done
             FROM records
             WHERE budget_id = ?1
             ORDER BY id ASC",
        )?;
        let rows = stmt
            .query_map(params![budget_id], |row| {
                Ok((
                    row.get::<_, i64>(0)? as i32,
                    row.get::<_, i64>(1)? as i32,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get::<_, i64>(5)? as i32,
                    row.get(6)?,
                    row.get::<_, bool>(7)?,
                    row.get::<_, bool>(8)?,
                ))
            })?
            .collect::<Result<Vec<_>>>()?;
        rows
    };

    let mut records = Vec::new();
    for (id, bid, record_type, emoji, label, amount, notes, is_adjustment, is_done) in raw_rows {
        let tags = load_tags_for_record(conn, id)?;
        records.push(BudgetRecord {
            id,
            budget_id: bid,
            record_type,
            emoji,
            label,
            amount,
            notes,
            is_adjustment,
            is_done,
            tags,
        });
    }
    Ok(records)
}

/// Load a single budget row (already having the id) and its records.
pub fn load_budget_by_id(conn: &Connection, id: i32) -> Result<BudgetDetail> {
    let (name, start_date, end_date, status, notes, created_at) = conn.query_row(
        "SELECT name, start_date, end_date, status, notes, created_at FROM budgets WHERE id = ?1",
        params![id],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
            ))
        },
    )?;
    let records = load_records_for_budget(conn, id)?;
    Ok(BudgetDetail {
        id,
        name,
        start_date,
        end_date,
        status,
        notes,
        created_at,
        records,
    })
}

// ── Repository functions ───────────────────────────────────────────────────────

/// Returns lightweight summaries (no records) with precomputed inflow/outflow totals.
pub fn list_budgets(conn: &Connection) -> Result<Vec<BudgetSummary>> {
    let mut stmt = conn.prepare(
        "SELECT b.id, b.name, b.start_date, b.end_date, b.status, b.created_at,
                COALESCE(SUM(CASE WHEN r.type='inflow'  THEN r.amount ELSE 0 END), 0) AS total_inflow,
                COALESCE(SUM(CASE WHEN r.type='outflow' THEN r.amount ELSE 0 END), 0) AS total_outflow,
                COUNT(CASE WHEN r.type='outflow' AND r.is_done=0 THEN 1 END) AS open_outflow_count,
                COALESCE(SUM(CASE WHEN r.type='outflow' AND r.is_done=0 THEN r.amount ELSE 0 END), 0) AS open_outflow,
                COUNT(r.id) AS record_count
         FROM budgets b
         LEFT JOIN records r ON b.id = r.budget_id
         GROUP BY b.id
         ORDER BY b.id DESC",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(BudgetSummary {
                id: row.get::<_, i64>(0)? as i32,
                name: row.get(1)?,
                start_date: row.get(2)?,
                end_date: row.get(3)?,
                status: row.get(4)?,
                created_at: row.get(5)?,
                total_inflow: row.get(6)?,
                total_outflow: row.get(7)?,
                open_outflow_count: row.get(8)?,
                open_outflow: row.get(9)?,
                record_count: row.get(10)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn get_budget(conn: &Connection, id: i32) -> Result<BudgetDetail> {
    load_budget_by_id(conn, id)
}

pub fn create_budget(
    conn: &Connection,
    name: &str,
    start_date: &str,
    end_date: &str,
    notes: Option<&str>,
) -> Result<BudgetDetail> {
    conn.execute(
        "INSERT INTO budgets (name, start_date, end_date, notes) VALUES (?1, ?2, ?3, ?4)",
        params![name, start_date, end_date, notes],
    )?;
    let id = conn.last_insert_rowid() as i32;
    load_budget_by_id(conn, id)
}

pub fn update_budget(
    conn: &Connection,
    id: i32,
    name: &str,
    start_date: &str,
    end_date: &str,
    status: &str,
    notes: Option<&str>,
) -> Result<BudgetDetail> {
    conn.execute(
        "UPDATE budgets SET name = ?1, start_date = ?2, end_date = ?3, status = ?4, notes = ?5 WHERE id = ?6",
        params![name, start_date, end_date, status, notes, id],
    )?;
    load_budget_by_id(conn, id)
}

pub fn delete_budget(conn: &Connection, id: i32) -> Result<()> {
    conn.execute("DELETE FROM budgets WHERE id = ?1", params![id])?;
    Ok(())
}

/// Clone a budget: create a new `plan` budget with the given name / dates, then
/// copy every record (and its tag associations) from `source_id` into it.
/// Cloned records always have `is_adjustment = false` and `is_done = false` — the new
/// budget is a plan, not an overdue active budget, and none of its money has moved.
/// The original budget is unchanged.
pub fn duplicate_budget(
    conn: &Connection,
    source_id: i32,
    name: &str,
    start_date: &str,
    end_date: &str,
) -> Result<BudgetDetail> {
    // Load source records and notes before opening the transaction so borrows
    // from the SELECT don't overlap the INSERT borrow.
    let source_records = load_records_for_budget(conn, source_id)?;
    let source_notes: Option<String> = conn
        .query_row(
            "SELECT notes FROM budgets WHERE id = ?1",
            params![source_id],
            |row| row.get(0),
        )
        .ok()
        .flatten();

    // Rolls back when dropped, so an error can't leave the connection mid-transaction.
    let transaction = conn.unchecked_transaction()?;

    // 1. Create the new budget row (status defaults to 'plan' in schema), carrying notes.
    conn.execute(
        "INSERT INTO budgets (name, start_date, end_date, notes) VALUES (?1, ?2, ?3, ?4)",
        params![name, start_date, end_date, source_notes],
    )?;
    let new_budget_id = conn.last_insert_rowid() as i32;

    // 2. Copy each record and its tags.
    for src in &source_records {
        conn.execute(
            "INSERT INTO records (budget_id, type, emoji, label, amount, notes, is_adjustment) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
            params![
                new_budget_id,
                src.record_type,
                src.emoji,
                src.label,
                src.amount,
                src.notes,
            ],
        )?;
        let new_record_id = conn.last_insert_rowid() as i32;

        for tag in &src.tags {
            conn.execute(
                "INSERT INTO record_tags (record_id, tag_id) VALUES (?1, ?2)",
                params![new_record_id, tag.id],
            )?;
        }
    }

    transaction.commit()?;

    load_budget_by_id(conn, new_budget_id)
}

/// Today's date in the user's local time, as ISO `YYYY-MM-DD`.
///
/// This is the only place record logic reads the clock. Everything below takes
/// `today` as an argument so tests can pin the date instead of depending on when
/// they run.
pub(crate) fn local_today(conn: &Connection) -> String {
    conn.query_row("SELECT date('now','localtime')", [], |row| row.get(0))
        .unwrap_or_default()
}

/// Whether a record added to `budget_id` on `today` is an adjustment: true only if
/// the budget is active AND strictly past its end_date (end_date < today — the
/// "needs review" condition). Dates are ISO ("2026-06-01"), so they compare lexically.
pub(crate) fn is_adjustment_on(conn: &Connection, budget_id: i32, today: &str) -> bool {
    conn.query_row(
        "SELECT status, end_date FROM budgets WHERE id = ?1",
        params![budget_id],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    )
    .map(|(status, end_date)| status == "active" && end_date.as_str() < today)
    .unwrap_or(false)
}

pub fn create_record(
    conn: &Connection,
    budget_id: i32,
    record_type: &str,
    emoji: &str,
    label: &str,
    amount: i32,
    notes: Option<&str>,
) -> Result<BudgetRecord> {
    let today = local_today(conn);
    create_record_on(conn, budget_id, record_type, emoji, label, amount, notes, &today)
}

/// `create_record` with an explicit `today`, so the adjustment rule can be tested
/// against a fixed date.
#[allow(clippy::too_many_arguments)]
pub(crate) fn create_record_on(
    conn: &Connection,
    budget_id: i32,
    record_type: &str,
    emoji: &str,
    label: &str,
    amount: i32,
    notes: Option<&str>,
    today: &str,
) -> Result<BudgetRecord> {
    let is_adjustment = is_adjustment_on(conn, budget_id, today);

    conn.execute(
        "INSERT INTO records (budget_id, type, emoji, label, amount, notes, is_adjustment) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![budget_id, record_type, emoji, label, amount, notes, is_adjustment],
    )?;
    let id = conn.last_insert_rowid() as i32;
    Ok(BudgetRecord {
        id,
        budget_id,
        record_type: record_type.to_string(),
        emoji: emoji.to_string(),
        label: label.to_string(),
        amount,
        notes: notes.map(|s| s.to_string()),
        is_adjustment,
        is_done: false,
        tags: vec![],
    })
}

pub fn update_record(
    conn: &Connection,
    id: i32,
    emoji: &str,
    label: &str,
    amount: i32,
    notes: Option<&str>,
) -> Result<BudgetRecord> {
    conn.execute(
        "UPDATE records SET emoji = ?1, label = ?2, amount = ?3, notes = ?4 WHERE id = ?5",
        params![emoji, label, amount, notes, id],
    )?;
    let (budget_id, record_type, is_adjustment, is_done): (i32, String, bool, bool) = conn.query_row(
        "SELECT budget_id, type, is_adjustment, is_done FROM records WHERE id = ?1",
        params![id],
        |row| {
            Ok((
                row.get::<_, i64>(0)? as i32,
                row.get(1)?,
                row.get::<_, bool>(2)?,
                row.get::<_, bool>(3)?,
            ))
        },
    )?;
    let tags = load_tags_for_record(conn, id)?;
    Ok(BudgetRecord {
        id,
        budget_id,
        record_type,
        emoji: emoji.to_string(),
        label: label.to_string(),
        amount,
        notes: notes.map(|s| s.to_string()),
        is_adjustment,
        is_done,
        tags,
    })
}

pub fn delete_record(conn: &Connection, id: i32) -> Result<()> {
    conn.execute("DELETE FROM records WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn set_record_tags(conn: &Connection, record_id: i32, tag_ids: &[i32]) -> Result<BudgetRecord> {
    // Replace all tags for this record atomically
    // Rolls back when dropped, so an error can't leave the connection mid-transaction.
    let transaction = conn.unchecked_transaction()?;
    conn.execute(
        "DELETE FROM record_tags WHERE record_id = ?1",
        params![record_id],
    )?;
    for tag_id in tag_ids {
        conn.execute(
            "INSERT INTO record_tags (record_id, tag_id) VALUES (?1, ?2)",
            params![record_id, tag_id],
        )?;
    }
    transaction.commit()?;

    load_record(conn, record_id)
}

/// Mark a record as done (the money was sent or received), or undo that.
pub fn set_record_done(conn: &Connection, record_id: i32, is_done: bool) -> Result<BudgetRecord> {
    conn.execute("UPDATE records SET is_done = ?1 WHERE id = ?2", params![is_done, record_id])?;
    load_record(conn, record_id)
}

fn load_record(conn: &Connection, record_id: i32) -> Result<BudgetRecord> {
    let tags = load_tags_for_record(conn, record_id)?;
    conn.query_row(
        "SELECT budget_id, type, emoji, label, amount, notes, is_adjustment, is_done \
         FROM records WHERE id = ?1",
        params![record_id],
        |row| {
            Ok(BudgetRecord {
                id: record_id,
                budget_id: row.get(0)?,
                record_type: row.get(1)?,
                emoji: row.get(2)?,
                label: row.get(3)?,
                amount: row.get(4)?,
                notes: row.get(5)?,
                is_adjustment: row.get(6)?,
                is_done: row.get(7)?,
                tags,
            })
        },
    )
}

// ── Stats ──────────────────────────────────────────────────────────────────────

/// Build a dynamic WHERE clause and params vector for the given filter.
/// Returns (where_clause, params_vec).
/// The where_clause starts with " WHERE 1=1" and appends conditions.
/// The base_only flag stops before adding the exclude clause (drives base_tags).
fn build_filter_sql(filter: &StatsFilter, base_only: bool) -> (String, Vec<rusqlite::types::Value>) {
    use rusqlite::types::Value;

    let mut clause = " WHERE 1=1".to_string();
    let mut values: Vec<Value> = Vec::new();

    // Type axis
    if let Some(ref rt) = filter.record_type {
        clause.push_str(" AND r.type = ?");
        values.push(Value::Text(rt.clone()));
    }

    // Budget scope
    if let Some(ref budget_ids) = filter.budget_ids {
        let placeholders = vec!["?"; budget_ids.len()].join(", ");
        clause.push_str(&format!(" AND r.budget_id IN ({placeholders})"));
        values.extend(budget_ids.iter().map(|id| Value::Integer(*id as i64)));
    }

    // AND-include: each include tag narrows via a subquery
    for tag_id in &filter.tag_ids {
        clause.push_str(" AND r.id IN (SELECT record_id FROM record_tags WHERE tag_id = ?)");
        values.push(Value::Integer(*tag_id as i64));
    }

    // OR-exclude (only in the full filter, not base)
    if !base_only && !filter.exclude_tag_ids.is_empty() {
        let placeholders = filter
            .exclude_tag_ids
            .iter()
            .map(|_| "?")
            .collect::<Vec<_>>()
            .join(", ");
        clause.push_str(&format!(
            " AND r.id NOT IN (SELECT record_id FROM record_tags WHERE tag_id IN ({}))",
            placeholders
        ));
        for eid in &filter.exclude_tag_ids {
            values.push(Value::Integer(*eid as i64));
        }
    }

    (clause, values)
}

pub fn get_stats_summary(conn: &Connection, filter: StatsFilter) -> Result<StatsSummary> {
    let (full_where, full_vals) = build_filter_sql(&filter, false);
    let (base_where, base_vals) = build_filter_sql(&filter, true);

    // ── 1. Totals + lifecycle split ────────────────────────────────────────────
    let agg_sql = format!(
        "SELECT b.status, r.type, COALESCE(SUM(r.amount), 0)
         FROM records r
         JOIN budgets b ON b.id = r.budget_id
         {}
         GROUP BY b.status, r.type",
        full_where
    );

    let mut total_inflow: i64 = 0;
    let mut total_outflow: i64 = 0;
    let mut inflow_by_status: HashMap<String, i64> = HashMap::new();
    let mut outflow_by_status: HashMap<String, i64> = HashMap::new();

    {
        let mut stmt = conn.prepare(&agg_sql)?;
        let params_ref: Vec<&dyn rusqlite::types::ToSql> =
            full_vals.iter().map(|v| v as &dyn rusqlite::types::ToSql).collect();
        let rows = stmt.query_map(params_ref.as_slice(), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?;
        for row in rows {
            let (status, rtype, amount) = row?;
            if rtype == "inflow" {
                *inflow_by_status.entry(status).or_insert(0) += amount;
                total_inflow += amount;
            } else {
                *outflow_by_status.entry(status.clone()).or_insert(0) += amount;
                total_outflow += amount;
            }
        }
    }

    // ── 2. Match count + distinct budgets ─────────────────────────────────────
    let count_sql = format!(
        "SELECT COUNT(*), COUNT(DISTINCT r.budget_id)
         FROM records r
         JOIN budgets b ON b.id = r.budget_id
         {}",
        full_where
    );
    let (match_count, match_budgets): (i32, i32) = {
        let mut stmt = conn.prepare(&count_sql)?;
        let params_ref: Vec<&dyn rusqlite::types::ToSql> =
            full_vals.iter().map(|v| v as &dyn rusqlite::types::ToSql).collect();
        stmt.query_row(params_ref.as_slice(), |row| {
            Ok((
                row.get::<_, i64>(0)? as i32,
                row.get::<_, i64>(1)? as i32,
            ))
        })?
    };

    // ── 3. by_tag — co-occurring tags on the FULL filtered set ────────────────
    // Exclude the include-tags themselves (they're on every matching record → 100% noise).
    let include_tag_set: std::collections::HashSet<i32> =
        filter.tag_ids.iter().cloned().collect();

    let tag_sql = format!(
        "SELECT t.id, t.name, t.color,
                COALESCE(SUM(CASE WHEN r.type='inflow'  THEN r.amount ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN r.type='outflow' THEN r.amount ELSE 0 END), 0)
         FROM records r
         JOIN budgets b ON b.id = r.budget_id
         JOIN record_tags rt ON rt.record_id = r.id
         JOIN tags t ON t.id = rt.tag_id
         {}
         GROUP BY t.id
         ORDER BY (SUM(r.amount)) DESC",
        full_where
    );

    let mut by_tag: Vec<TagStat> = {
        let mut stmt = conn.prepare(&tag_sql)?;
        let params_ref: Vec<&dyn rusqlite::types::ToSql> =
            full_vals.iter().map(|v| v as &dyn rusqlite::types::ToSql).collect();
        let rows = stmt.query_map(params_ref.as_slice(), |row| {
            Ok(TagStat {
                tag_id: row.get::<_, i64>(0)? as i32,
                tag_name: row.get(1)?,
                tag_color: row.get(2)?,
                inflow: row.get(3)?,
                outflow: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>>>()?
            .into_iter()
            .filter(|ts| !include_tag_set.contains(&ts.tag_id))
            .collect()
    };

    // Append a "misc" bucket for untagged records in the filtered set.
    let misc_sql = format!(
        "SELECT
                COALESCE(SUM(CASE WHEN r.type='inflow'  THEN r.amount ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN r.type='outflow' THEN r.amount ELSE 0 END), 0),
                COUNT(*)
         FROM records r
         JOIN budgets b ON b.id = r.budget_id
         {}
         AND r.id NOT IN (SELECT record_id FROM record_tags)",
        full_where
    );
    {
        let mut stmt = conn.prepare(&misc_sql)?;
        let params_ref: Vec<&dyn rusqlite::types::ToSql> =
            full_vals.iter().map(|v| v as &dyn rusqlite::types::ToSql).collect();
        let (misc_inflow, misc_outflow, misc_count): (i64, i64, i64) =
            stmt.query_row(params_ref.as_slice(), |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                ))
            })?;
        if misc_count > 0 {
            by_tag.push(TagStat {
                tag_id: 0,
                tag_name: "misc".to_string(),
                tag_color: "gray".to_string(),
                inflow: misc_inflow,
                outflow: misc_outflow,
            });
        }
    }

    // ── 4. base_tags — real tags on the BASE set (pre-exclude) ────────────────
    let base_tag_sql = format!(
        "SELECT t.id, t.name, t.color,
                COALESCE(SUM(CASE WHEN r.type='inflow'  THEN r.amount ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN r.type='outflow' THEN r.amount ELSE 0 END), 0)
         FROM records r
         JOIN budgets b ON b.id = r.budget_id
         JOIN record_tags rt ON rt.record_id = r.id
         JOIN tags t ON t.id = rt.tag_id
         {}
         GROUP BY t.id
         ORDER BY (SUM(r.amount)) DESC",
        base_where
    );

    let base_tags: Vec<TagStat> = {
        let mut stmt = conn.prepare(&base_tag_sql)?;
        let params_ref: Vec<&dyn rusqlite::types::ToSql> =
            base_vals.iter().map(|v| v as &dyn rusqlite::types::ToSql).collect();
        let rows = stmt.query_map(params_ref.as_slice(), |row| {
            Ok(TagStat {
                tag_id: row.get::<_, i64>(0)? as i32,
                tag_name: row.get(1)?,
                tag_color: row.get(2)?,
                inflow: row.get(3)?,
                outflow: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>>>()?
            .into_iter()
            .filter(|ts| !include_tag_set.contains(&ts.tag_id))
            .collect()
    };

    Ok(StatsSummary {
        total_inflow,
        total_outflow,
        match_count,
        match_budgets,
        inflow_by_status,
        outflow_by_status,
        by_tag,
        base_tags,
    })
}

/// What one tag adds up to in each budget, over the records that match the filter.
/// Budgets where the tag is not used are left out. `tag_id` 0 is the "misc" bucket of
/// untagged records, as in `StatsSummary::by_tag`.
pub fn get_tag_budget_stats(
    conn: &Connection,
    filter: &StatsFilter,
    tag_id: i32,
) -> Result<Vec<TagBudgetStat>> {
    use rusqlite::types::Value;

    let (mut clause, mut values) = build_filter_sql(filter, false);
    if tag_id == 0 {
        clause.push_str(" AND r.id NOT IN (SELECT record_id FROM record_tags)");
    } else {
        clause.push_str(" AND r.id IN (SELECT record_id FROM record_tags WHERE tag_id = ?)");
        values.push(Value::Integer(tag_id as i64));
    }

    let mut stmt = conn.prepare(&format!(
        "SELECT r.budget_id,
                COALESCE(SUM(CASE WHEN r.type='inflow'  THEN r.amount ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN r.type='outflow' THEN r.amount ELSE 0 END), 0)
         FROM records r
         {clause}
         GROUP BY r.budget_id
         ORDER BY r.budget_id",
    ))?;
    let rows = stmt.query_map(rusqlite::params_from_iter(values), |row| {
        Ok(TagBudgetStat { budget_id: row.get(0)?, inflow: row.get(1)?, outflow: row.get(2)? })
    })?;
    rows.collect()
}

/// Returns all records carrying the given tag, with their parent budget's name.
pub fn list_records_by_tag(conn: &Connection, tag_id: i32) -> Result<Vec<TagRecord>> {
    let mut stmt = conn.prepare(
        "SELECT r.id, r.budget_id, b.name, r.type, r.emoji, r.label, r.amount, r.is_adjustment
         FROM records r
         JOIN budgets b ON b.id = r.budget_id
         JOIN record_tags rt ON rt.record_id = r.id
         WHERE rt.tag_id = ?1
         ORDER BY r.id ASC",
    )?;
    let rows = stmt
        .query_map(params![tag_id], |row| {
            Ok(TagRecord {
                id: row.get::<_, i64>(0)? as i32,
                budget_id: row.get::<_, i64>(1)? as i32,
                budget_name: row.get(2)?,
                record_type: row.get(3)?,
                emoji: row.get(4)?,
                label: row.get(5)?,
                amount: row.get::<_, i64>(6)? as i32,
                is_adjustment: row.get::<_, bool>(7)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
    Ok(rows)
}

// ── Tests ──────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{tags, test_conn};

    fn make_budget(conn: &Connection) -> BudgetDetail {
        create_budget(conn, "Test Budget", "2026-01-01", "2026-12-31", None).unwrap()
    }

    // ── Budget CRUD ──────────────────────────────────────────────────────────

    #[test]
    fn create_and_get_budget() {
        let conn = test_conn();
        let budget = create_budget(&conn, "My Budget", "2026-01-01", "2026-12-31", None).unwrap();
        assert_eq!(budget.name, "My Budget");
        assert_eq!(budget.start_date, "2026-01-01");
        assert_eq!(budget.end_date, "2026-12-31");
        assert_eq!(budget.status, "plan");
        assert!(budget.records.is_empty());

        let fetched = get_budget(&conn, budget.id).unwrap();
        assert_eq!(fetched.id, budget.id);
        assert_eq!(fetched.name, "My Budget");
    }

    #[test]
    fn update_budget_fields() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let updated =
            update_budget(&conn, budget.id, "Renamed", "2026-02-01", "2026-11-30", "active", None)
                .unwrap();
        assert_eq!(updated.name, "Renamed");
        assert_eq!(updated.status, "active");
    }

    #[test]
    fn delete_budget_cascades() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        create_record(&conn, budget.id, "inflow", "💰", "Salary", 5_000_000, None).unwrap();

        delete_budget(&conn, budget.id).unwrap();

        // Budget should be gone
        assert!(get_budget(&conn, budget.id).is_err());
        // Records should cascade-delete
        let count: i32 = conn
            .query_row(
                "SELECT COUNT(*) FROM records WHERE budget_id = ?1",
                params![budget.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn done_tick_is_saved_and_survives_edits() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let record = create_record(&conn, budget.id, "outflow", "🏠", "Rent", 100, None).unwrap();
        assert!(!record.is_done);

        assert!(set_record_done(&conn, record.id, true).unwrap().is_done);
        assert!(update_record(&conn, record.id, "🏠", "Rent", 200, None).unwrap().is_done);
        assert!(set_record_tags(&conn, record.id, &[]).unwrap().is_done);
        assert!(get_budget(&conn, budget.id).unwrap().records[0].is_done);

        assert!(!set_record_done(&conn, record.id, false).unwrap().is_done);
    }

    #[test]
    fn duplicated_records_are_not_done() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let record = create_record(&conn, budget.id, "outflow", "🏠", "Rent", 100, None).unwrap();
        set_record_done(&conn, record.id, true).unwrap();
        let copy = duplicate_budget(&conn, budget.id, "Copy", "2027-01-01", "2027-01-31").unwrap();
        assert!(!copy.records[0].is_done);
    }

    #[test]
    fn list_budgets_sums_outflow_that_is_not_done() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        create_record(&conn, budget.id, "inflow", "💰", "Salary", 5, None).unwrap();
        let rent = create_record(&conn, budget.id, "outflow", "🏠", "Rent", 100, None).unwrap();
        for label in ["Car", "House"] {
            create_record(&conn, budget.id, "outflow", "💸", label, 2_000_000_000, None).unwrap();
        }
        set_record_done(&conn, rent.id, true).unwrap();

        let summary = &list_budgets(&conn).unwrap()[0];
        assert_eq!(summary.open_outflow_count, 2);
        assert_eq!(summary.open_outflow, 4_000_000_000);
    }

    #[test]
    fn list_budgets_counts_records_per_budget() {
        let conn = test_conn();
        let tag_ids = ["home", "food"].map(|name| tags::create_tag(&conn, name, "blue").unwrap().id);
        let empty = make_budget(&conn);
        let single = make_budget(&conn);
        let several = make_budget(&conn);
        create_record(&conn, single.id, "outflow", "🏠", "Rent", 100, None).unwrap();
        create_record(&conn, several.id, "inflow", "💰", "Salary", 500, None).unwrap();
        let done = create_record(&conn, several.id, "outflow", "🏠", "Rent", 100, None).unwrap();
        create_record(&conn, several.id, "outflow", "🛒", "Groceries", 50, None).unwrap();
        // Done records count too, and a record with two tags counts once.
        set_record_done(&conn, done.id, true).unwrap();
        set_record_tags(&conn, done.id, &tag_ids).unwrap();

        let counts: HashMap<i32, i32> = list_budgets(&conn)
            .unwrap()
            .into_iter()
            .map(|summary| (summary.id, summary.record_count))
            .collect();
        assert_eq!(counts, HashMap::from([(empty.id, 0), (single.id, 1), (several.id, 3)]));
    }

    #[test]
    fn list_budgets_ordered_desc() {
        let conn = test_conn();
        let budget1 = make_budget(&conn);
        let budget2 = create_budget(&conn, "Second", "2026-01-01", "2026-12-31", None).unwrap();
        let list = list_budgets(&conn).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, budget2.id); // newest first
        assert_eq!(list[1].id, budget1.id);
    }

    #[test]
    fn list_budgets_returns_precomputed_totals() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        create_record(&conn, budget.id, "inflow", "💰", "Salary", 3_000_000, None).unwrap();
        create_record(&conn, budget.id, "outflow", "🛒", "Groceries", 500_000, None).unwrap();
        create_record(&conn, budget.id, "inflow", "💰", "Bonus", 1_000_000, None).unwrap();

        let list = list_budgets(&conn).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].total_inflow, 4_000_000);
        assert_eq!(list[0].total_outflow, 500_000);
    }

    #[test]
    fn list_budgets_empty_totals_for_budget_without_records() {
        let conn = test_conn();
        make_budget(&conn);
        let list = list_budgets(&conn).unwrap();
        assert_eq!(list[0].total_inflow, 0);
        assert_eq!(list[0].total_outflow, 0);
    }

    #[test]
    fn empty_budget_has_empty_records() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let fetched = get_budget(&conn, budget.id).unwrap();
        assert!(fetched.records.is_empty());
    }

    // ── Record CRUD ──────────────────────────────────────────────────────────

    #[test]
    fn create_and_update_record() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let record =
            create_record(&conn, budget.id, "inflow", "💰", "Salary", 5_000_000, Some("monthly"))
                .unwrap();
        assert_eq!(record.record_type, "inflow");
        assert_eq!(record.amount, 5_000_000);
        assert_eq!(record.notes.as_deref(), Some("monthly"));
        assert!(!record.is_adjustment);

        let updated = update_record(&conn, record.id, "💸", "Bonus", 1_000_000, None).unwrap();
        assert_eq!(updated.label, "Bonus");
        assert_eq!(updated.amount, 1_000_000);
        assert_eq!(updated.record_type, "inflow");  // unchanged
        assert_eq!(updated.budget_id, budget.id);   // unchanged
        assert!(!updated.is_adjustment);             // unchanged
        assert!(updated.notes.is_none());
    }

    #[test]
    fn zero_amount_record_accepted() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let record = create_record(&conn, budget.id, "outflow", "📝", "Zero item", 0, None).unwrap();
        assert_eq!(record.amount, 0);
    }

    #[test]
    fn delete_record_works() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let record = create_record(&conn, budget.id, "inflow", "💰", "Salary", 1000, None).unwrap();
        delete_record(&conn, record.id).unwrap();
        let fetched = get_budget(&conn, budget.id).unwrap();
        assert!(fetched.records.is_empty());
    }

    // ── is_adjustment ────────────────────────────────────────────────────────

    #[test]
    fn is_adjustment_false_for_plan_status() {
        let conn = test_conn();
        // Budget in "plan" status with past end date — not active, so no adjustment
        let budget = create_budget(&conn, "Past Plan", "2020-01-01", "2020-01-31", None).unwrap();
        assert_eq!(budget.status, "plan");
        let record = create_record(&conn, budget.id, "outflow", "📝", "Item", 100, None).unwrap();
        assert!(!record.is_adjustment);
    }

    #[test]
    fn is_adjustment_false_for_active_future_budget() {
        let conn = test_conn();
        let budget = create_budget(&conn, "Future Active", "2026-01-01", "9999-12-31", None).unwrap();
        update_budget(&conn, budget.id, "Future Active", "2026-01-01", "9999-12-31", "active", None).unwrap();
        let record = create_record(&conn, budget.id, "outflow", "📝", "Item", 100, None).unwrap();
        assert!(!record.is_adjustment);
    }

    #[test]
    fn is_adjustment_true_for_active_past_budget() {
        let conn = test_conn();
        // end_date in 2020 is strictly before today (2026)
        let budget = create_budget(&conn, "Past Active", "2020-01-01", "2020-01-31", None).unwrap();
        update_budget(&conn, budget.id, "Past Active", "2020-01-01", "2020-01-31", "active", None).unwrap();
        let record = create_record(&conn, budget.id, "outflow", "📝", "Late entry", 100, None).unwrap();
        assert!(record.is_adjustment);
    }

    #[test]
    fn is_adjustment_immutable_on_update() {
        let conn = test_conn();
        let budget = create_budget(&conn, "Past Active", "2020-01-01", "2020-01-31", None).unwrap();
        update_budget(&conn, budget.id, "Past Active", "2020-01-01", "2020-01-31", "active", None).unwrap();
        let record = create_record(&conn, budget.id, "outflow", "📝", "Late entry", 100, None).unwrap();
        assert!(record.is_adjustment);

        // Update should NOT change is_adjustment
        let updated = update_record(&conn, record.id, "📝", "Updated label", 200, None).unwrap();
        assert!(updated.is_adjustment); // still true
    }

    // ── set_record_tags ──────────────────────────────────────────────────────

    #[test]
    fn set_record_tags_replace_all() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let record = create_record(&conn, budget.id, "outflow", "📝", "Groceries", 100, None).unwrap();

        let tag1 = tags::create_tag(&conn, "Food", "green").unwrap();
        let tag2 = tags::create_tag(&conn, "Essential", "blue").unwrap();
        let tag3 = tags::create_tag(&conn, "Luxury", "red").unwrap();

        // Assign two tags
        let with_two = set_record_tags(&conn, record.id, &[tag1.id, tag2.id]).unwrap();
        assert_eq!(with_two.tags.len(), 2);

        // Replace with only tag3
        let with_one = set_record_tags(&conn, record.id, &[tag3.id]).unwrap();
        assert_eq!(with_one.tags.len(), 1);
        assert_eq!(with_one.tags[0].id, tag3.id);

        // Clear all tags
        let cleared = set_record_tags(&conn, record.id, &[]).unwrap();
        assert!(cleared.tags.is_empty());
    }

    // ── is_adjustment boundary dates ─────────────────────────────────────────
    //
    // These pin `today` instead of reading the clock, so they give the same
    // result whatever day (or second around midnight) the suite runs.

    const PINNED_TODAY: &str = "2026-06-15";

    fn adjustment_for_end_date(end_date: &str, today: &str) -> bool {
        let conn = test_conn();
        let budget = create_budget(&conn, "Active", "2020-01-01", end_date, None).unwrap();
        update_budget(&conn, budget.id, "Active", "2020-01-01", end_date, "active", None).unwrap();
        create_record_on(&conn, budget.id, "outflow", "📝", "Item", 100, None, today)
            .unwrap()
            .is_adjustment
    }

    #[test]
    fn is_adjustment_boundary_today_not_overdue() {
        // end_date == today: strictly-past condition is false (not overdue yet)
        assert!(
            !adjustment_for_end_date(PINNED_TODAY, PINNED_TODAY),
            "end_date == today must not set is_adjustment"
        );
    }

    #[test]
    fn is_adjustment_boundary_yesterday_is_overdue() {
        // end_date == yesterday: strictly past → is_adjustment = true
        assert!(
            adjustment_for_end_date("2026-06-14", PINNED_TODAY),
            "end_date == yesterday must set is_adjustment"
        );
    }

    #[test]
    fn is_adjustment_boundary_tomorrow_not_overdue() {
        assert!(!adjustment_for_end_date("2026-06-16", PINNED_TODAY));
    }

    #[test]
    fn is_adjustment_across_year_end() {
        // A budget ending Dec 31 is not overdue on Dec 31, and is overdue on Jan 1.
        assert!(!adjustment_for_end_date("2026-12-31", "2026-12-31"));
        assert!(adjustment_for_end_date("2026-12-31", "2027-01-01"));
    }

    #[test]
    fn local_today_is_iso_date() {
        let conn = test_conn();
        let today = local_today(&conn);
        assert_eq!(today.len(), 10, "expected YYYY-MM-DD, got {today:?}");
        assert_eq!(&today[4..5], "-");
        assert_eq!(&today[7..8], "-");
    }

    // ── get_stats_summary ────────────────────────────────────────────────────

    fn make_filter_empty() -> StatsFilter {
        StatsFilter { tag_ids: vec![], exclude_tag_ids: vec![], record_type: None, budget_ids: None }
    }

    #[test]
    fn stats_empty_db_returns_zeros() {
        let conn = test_conn();
        let summary = get_stats_summary(&conn, make_filter_empty()).unwrap();
        assert_eq!(summary.total_inflow, 0);
        assert_eq!(summary.total_outflow, 0);
        assert_eq!(summary.match_count, 0);
        assert_eq!(summary.match_budgets, 0);
        assert!(summary.by_tag.is_empty());
        assert!(summary.base_tags.is_empty());
    }

    // ── Totals above i32::MAX (2,147,483,647) ────────────────────────────────

    const LARGE_AMOUNT: i32 = 2_000_000_000;
    const LARGE_TOTAL: i64 = 4_000_000_000;

    #[test]
    fn list_budgets_totals_above_i32_max() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        for record_type in ["inflow", "outflow"] {
            for label in ["First", "Second"] {
                create_record(&conn, budget.id, record_type, "💰", label, LARGE_AMOUNT, None).unwrap();
            }
        }

        let summaries = list_budgets(&conn).unwrap();
        assert_eq!(summaries[0].total_inflow, LARGE_TOTAL);
        assert_eq!(summaries[0].total_outflow, LARGE_TOTAL);
    }

    #[test]
    fn stats_totals_above_i32_max() {
        let conn = test_conn();
        let tag = tags::create_tag(&conn, "house", "blue").unwrap();
        // Two budgets in different statuses, so every total passes i32::MAX:
        // grand total, per status, per tag and the untagged "misc" bucket.
        let plan_budget = make_budget(&conn);
        let active_budget = make_budget(&conn);
        conn.execute("UPDATE budgets SET status = 'active' WHERE id = ?1", params![active_budget.id])
            .unwrap();
        for budget_id in [plan_budget.id, active_budget.id] {
            for record_type in ["inflow", "outflow"] {
                create_record(&conn, budget_id, record_type, "💰", "Untagged", LARGE_AMOUNT, None).unwrap();
                let tagged =
                    create_record(&conn, budget_id, record_type, "🏠", "Tagged", LARGE_AMOUNT, None).unwrap();
                set_record_tags(&conn, tagged.id, &[tag.id]).unwrap();
            }
        }

        let summary = get_stats_summary(&conn, make_filter_empty()).unwrap();
        assert_eq!(summary.total_inflow, 2 * LARGE_TOTAL);
        assert_eq!(summary.total_outflow, 2 * LARGE_TOTAL);
        for status in ["plan", "active"] {
            assert_eq!(summary.inflow_by_status[status], LARGE_TOTAL);
            assert_eq!(summary.outflow_by_status[status], LARGE_TOTAL);
        }

        // "house" and the untagged "misc" bucket
        assert_eq!(summary.by_tag.len(), 2);
        assert_eq!(summary.base_tags.len(), 1);
        for tag_stat in summary.by_tag.iter().chain(&summary.base_tags) {
            assert_eq!(tag_stat.inflow, LARGE_TOTAL, "{}", tag_stat.tag_name);
            assert_eq!(tag_stat.outflow, LARGE_TOTAL, "{}", tag_stat.tag_name);
        }
    }

    #[test]
    fn stats_no_filter_aggregates_all() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        create_record(&conn, budget.id, "inflow", "💰", "Salary", 3_000_000, None).unwrap();
        create_record(&conn, budget.id, "outflow", "🛒", "Groceries", 500_000, None).unwrap();

        let summary = get_stats_summary(&conn, make_filter_empty()).unwrap();
        assert_eq!(summary.total_inflow, 3_000_000);
        assert_eq!(summary.total_outflow, 500_000);
        assert_eq!(summary.match_count, 2);
        assert_eq!(summary.match_budgets, 1);
    }

    #[test]
    fn stats_type_filter_inflow_only() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        create_record(&conn, budget.id, "inflow", "💰", "Salary", 3_000_000, None).unwrap();
        create_record(&conn, budget.id, "outflow", "🛒", "Groceries", 500_000, None).unwrap();

        let filter = StatsFilter {
            tag_ids: vec![],
            exclude_tag_ids: vec![],
            record_type: Some("inflow".to_string()),
            budget_ids: None,
        };
        let summary = get_stats_summary(&conn, filter).unwrap();
        assert_eq!(summary.total_inflow, 3_000_000);
        assert_eq!(summary.total_outflow, 0);
        assert_eq!(summary.match_count, 1);
    }

    #[test]
    fn stats_budget_scope() {
        let conn = test_conn();
        let june = make_budget(&conn);
        let july = make_budget(&conn);
        create_record(&conn, june.id, "outflow", "🛒", "Groceries", 100, None).unwrap();
        create_record(&conn, july.id, "outflow", "🛒", "Groceries", 250, None).unwrap();

        let scoped = |budget_ids: Vec<i32>| StatsFilter {
            budget_ids: Some(budget_ids),
            ..make_filter_empty()
        };
        let summary = get_stats_summary(&conn, scoped(vec![july.id])).unwrap();
        assert_eq!((summary.total_outflow, summary.match_budgets), (250, 1));
        let summary = get_stats_summary(&conn, scoped(vec![june.id, july.id])).unwrap();
        assert_eq!((summary.total_outflow, summary.match_budgets), (350, 2));
        assert_eq!(get_stats_summary(&conn, scoped(vec![])).unwrap().match_count, 0);
    }

    #[test]
    fn tag_budget_stats_sums_per_budget_and_follows_the_filter() {
        let conn = test_conn();
        let june = make_budget(&conn);
        let july = make_budget(&conn);
        let august = make_budget(&conn);
        let food = tags::create_tag(&conn, "food", "green").unwrap();
        let add = |budget_id: i32, record_type: &str, amount: i32, tag_ids: &[i32]| {
            let record = create_record(&conn, budget_id, record_type, "🛒", "Item", amount, None).unwrap();
            set_record_tags(&conn, record.id, tag_ids).unwrap();
        };
        add(june.id, "outflow", 2_000_000_000, &[food.id]);
        add(june.id, "outflow", 2_000_000_000, &[food.id]);
        add(june.id, "inflow", 30, &[food.id]);
        add(july.id, "outflow", 50, &[food.id]);
        add(august.id, "outflow", 70, &[]);

        let stats = |filter: StatsFilter, tag_id: i32| -> Vec<(i32, i64, i64)> {
            get_tag_budget_stats(&conn, &filter, tag_id)
                .unwrap()
                .into_iter()
                .map(|stat| (stat.budget_id, stat.inflow, stat.outflow))
                .collect()
        };
        assert_eq!(
            stats(make_filter_empty(), food.id),
            [(june.id, 30, 4_000_000_000), (july.id, 0, 50)]
        );
        assert_eq!(stats(make_filter_empty(), 0), [(august.id, 0, 70)]);
        let filter = StatsFilter {
            record_type: Some("outflow".to_string()),
            budget_ids: Some(vec![july.id, august.id]),
            ..make_filter_empty()
        };
        assert_eq!(stats(filter, food.id), [(july.id, 0, 50)]);
    }

    #[test]
    fn stats_include_tag_and_logic() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let tag_a = tags::create_tag(&conn, "food", "green").unwrap();
        let tag_b = tags::create_tag(&conn, "essential", "blue").unwrap();

        // Record carrying both tags
        let rec_both = create_record(&conn, budget.id, "outflow", "🛒", "Groceries", 200_000, None).unwrap();
        set_record_tags(&conn, rec_both.id, &[tag_a.id, tag_b.id]).unwrap();

        // Record carrying only tag_a
        let rec_a = create_record(&conn, budget.id, "outflow", "🍕", "Restaurant", 100_000, None).unwrap();
        set_record_tags(&conn, rec_a.id, &[tag_a.id]).unwrap();

        // Filter: include BOTH — should only return rec_both
        let filter = StatsFilter {
            tag_ids: vec![tag_a.id, tag_b.id],
            exclude_tag_ids: vec![],
            record_type: None,
            budget_ids: None,
        };
        let summary = get_stats_summary(&conn, filter).unwrap();
        assert_eq!(summary.match_count, 1);
        assert_eq!(summary.total_outflow, 200_000);
    }

    #[test]
    fn stats_exclude_tag_or_logic() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let tag_a = tags::create_tag(&conn, "food", "green").unwrap();
        let tag_b = tags::create_tag(&conn, "essential", "blue").unwrap();

        // Record with tag_a
        let rec_a = create_record(&conn, budget.id, "outflow", "🍕", "Lunch", 50_000, None).unwrap();
        set_record_tags(&conn, rec_a.id, &[tag_a.id]).unwrap();

        // Record with tag_b
        let rec_b = create_record(&conn, budget.id, "outflow", "🏠", "Rent", 1_000_000, None).unwrap();
        set_record_tags(&conn, rec_b.id, &[tag_b.id]).unwrap();

        // No-tag record
        let rec_none = create_record(&conn, budget.id, "inflow", "💰", "Salary", 3_000_000, None).unwrap();
        let _ = rec_none;

        // Exclude tag_a → only rec_b + rec_none remain (2 records)
        let filter = StatsFilter {
            tag_ids: vec![],
            exclude_tag_ids: vec![tag_a.id],
            record_type: None,
            budget_ids: None,
        };
        let summary = get_stats_summary(&conn, filter).unwrap();
        assert_eq!(summary.match_count, 2);
        assert_eq!(summary.total_inflow, 3_000_000);
        assert_eq!(summary.total_outflow, 1_000_000);
    }

    #[test]
    fn stats_misc_bucket_for_untagged_records() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        // Tagged record
        let tag = tags::create_tag(&conn, "work", "blue").unwrap();
        let rec_tagged = create_record(&conn, budget.id, "inflow", "💰", "Salary", 3_000_000, None).unwrap();
        set_record_tags(&conn, rec_tagged.id, &[tag.id]).unwrap();
        // Untagged record
        create_record(&conn, budget.id, "outflow", "🛒", "Cash", 100_000, None).unwrap();

        let summary = get_stats_summary(&conn, make_filter_empty()).unwrap();
        let misc = summary.by_tag.iter().find(|ts| ts.tag_id == 0);
        assert!(misc.is_some(), "should have a misc bucket for untagged records");
        let misc = misc.unwrap();
        assert_eq!(misc.tag_name, "misc");
        assert_eq!(misc.outflow, 100_000);
    }

    #[test]
    fn stats_include_tags_excluded_from_by_tag() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let tag = tags::create_tag(&conn, "food", "green").unwrap();
        let rec = create_record(&conn, budget.id, "outflow", "🛒", "Groceries", 200_000, None).unwrap();
        set_record_tags(&conn, rec.id, &[tag.id]).unwrap();

        // When food is the include tag, by_tag should NOT show food
        let filter = StatsFilter {
            tag_ids: vec![tag.id],
            exclude_tag_ids: vec![],
            record_type: None,
            budget_ids: None,
        };
        let summary = get_stats_summary(&conn, filter).unwrap();
        assert!(!summary.by_tag.iter().any(|ts| ts.tag_id == tag.id));
    }

    // ── list_records_by_tag ──────────────────────────────────────────────────

    #[test]
    fn list_records_by_tag_returns_correct_records() {
        let conn = test_conn();
        let budget = make_budget(&conn);
        let tag = tags::create_tag(&conn, "food", "green").unwrap();
        let other_tag = tags::create_tag(&conn, "work", "blue").unwrap();

        let rec1 = create_record(&conn, budget.id, "outflow", "🛒", "Groceries", 100_000, None).unwrap();
        set_record_tags(&conn, rec1.id, &[tag.id]).unwrap();

        let rec2 = create_record(&conn, budget.id, "inflow", "💰", "Salary", 3_000_000, None).unwrap();
        set_record_tags(&conn, rec2.id, &[other_tag.id]).unwrap();

        let by_tag = list_records_by_tag(&conn, tag.id).unwrap();
        assert_eq!(by_tag.len(), 1);
        assert_eq!(by_tag[0].id, rec1.id);
        assert_eq!(by_tag[0].budget_name, "Test Budget");
        assert_eq!(by_tag[0].amount, 100_000);
    }

    #[test]
    fn list_records_by_tag_empty_for_unused_tag() {
        let conn = test_conn();
        let _budget = make_budget(&conn);
        let tag = tags::create_tag(&conn, "unused", "gray").unwrap();
        let result = list_records_by_tag(&conn, tag.id).unwrap();
        assert!(result.is_empty());
    }

    // ── duplicate_budget ────────────────────────────────────────────────────

    #[test]
    fn duplicate_budget_copies_records() {
        let conn = test_conn();
        let source = make_budget(&conn);
        create_record(&conn, source.id, "inflow", "💰", "Salary", 5_000_000, None).unwrap();
        create_record(&conn, source.id, "outflow", "🛒", "Groceries", 300_000, Some("weekly shop")).unwrap();

        let dup = duplicate_budget(&conn, source.id, "Copy", "2026-02-01", "2026-02-28").unwrap();

        assert_eq!(dup.name, "Copy");
        assert_eq!(dup.start_date, "2026-02-01");
        assert_eq!(dup.end_date, "2026-02-28");
        assert_eq!(dup.status, "plan");
        assert_eq!(dup.records.len(), 2);
        // Records are copies — different ids, same content.
        assert_ne!(dup.records[0].id, source.id);
        assert_eq!(dup.records[0].record_type, "inflow");
        assert_eq!(dup.records[0].amount, 5_000_000);
        assert_eq!(dup.records[1].record_type, "outflow");
        assert_eq!(dup.records[1].notes, Some("weekly shop".to_string()));
    }

    #[test]
    fn duplicate_budget_source_unchanged() {
        let conn = test_conn();
        let source = make_budget(&conn);
        create_record(&conn, source.id, "inflow", "💰", "Salary", 1_000_000, None).unwrap();

        duplicate_budget(&conn, source.id, "Dup", "2026-03-01", "2026-03-31").unwrap();

        // Source is untouched.
        let reloaded = get_budget(&conn, source.id).unwrap();
        assert_eq!(reloaded.records.len(), 1);
        assert_eq!(reloaded.records[0].amount, 1_000_000);
    }

    #[test]
    fn duplicate_budget_carries_tags() {
        let conn = test_conn();
        let source = make_budget(&conn);
        let tag_a = tags::create_tag(&conn, "food", "green").unwrap();
        let tag_b = tags::create_tag(&conn, "essential", "blue").unwrap();

        let rec = create_record(&conn, source.id, "outflow", "🛒", "Groceries", 200_000, None).unwrap();
        set_record_tags(&conn, rec.id, &[tag_a.id, tag_b.id]).unwrap();

        let dup = duplicate_budget(&conn, source.id, "Tag Copy", "2026-04-01", "2026-04-30").unwrap();

        assert_eq!(dup.records.len(), 1);
        let dup_rec = &dup.records[0];
        // Both tags carried over.
        assert_eq!(dup_rec.tags.len(), 2);
        let tag_ids: Vec<i32> = dup_rec.tags.iter().map(|t| t.id).collect();
        assert!(tag_ids.contains(&tag_a.id));
        assert!(tag_ids.contains(&tag_b.id));
    }

    #[test]
    fn duplicate_budget_is_adjustment_always_false() {
        let conn = test_conn();
        // Create a budget and mark it active, then create an adjustment record.
        let source = create_budget(&conn, "Past Active", "2020-01-01", "2020-01-31", None).unwrap();
        update_budget(&conn, source.id, "Past Active", "2020-01-01", "2020-01-31", "active", None).unwrap();
        // In tests `date('now','localtime')` is today (2026), so end_date 2020 is past → is_adjustment=true.
        let rec = create_record(&conn, source.id, "outflow", "📝", "Late item", 100, None).unwrap();
        assert!(rec.is_adjustment, "setup: record should be adjustment on overdue active budget");

        let dup = duplicate_budget(&conn, source.id, "Clean Copy", "2026-05-01", "2026-05-31").unwrap();

        assert_eq!(dup.records.len(), 1);
        assert!(!dup.records[0].is_adjustment, "cloned record must not carry is_adjustment flag");
    }

    #[test]
    fn duplicate_empty_budget_succeeds() {
        let conn = test_conn();
        let source = make_budget(&conn);
        // No records.
        let dup = duplicate_budget(&conn, source.id, "Empty Copy", "2026-06-01", "2026-06-30").unwrap();
        assert_eq!(dup.status, "plan");
        assert!(dup.records.is_empty());
    }
}
