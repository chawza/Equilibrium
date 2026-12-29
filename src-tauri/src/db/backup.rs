//! Backup and restore of the whole database file.
//!
//! Two rules keep data safe here:
//! - Copies go through SQLite's backup API, never `fs::copy`, so writes that are
//!   still in the `-wal` file are included.
//! - Nothing replaces an existing file until its replacement is complete, and a
//!   restore moves the current database aside instead of deleting it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::backup::{Backup, StepResult};
use rusqlite::{Connection, OpenFlags};

type BackupResult<T> = std::result::Result<T, String>;

const REQUIRED_TABLES: [&str; 4] = ["budgets", "records", "tags", "record_tags"];

/// `path` with `suffix` added to its file name: `a/x.db` + `-wal` → `a/x.db-wal`.
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name: OsString = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

// ── Copying ───────────────────────────────────────────────────────────────────

/// Whether both paths lead to the same file, also through links or a different spelling.
fn is_same_file(first: &Path, second: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if let (Ok(first_meta), Ok(second_meta)) =
            (std::fs::metadata(first), std::fs::metadata(second))
        {
            return first_meta.dev() == second_meta.dev() && first_meta.ino() == second_meta.ino();
        }
    }
    match (first.canonicalize(), second.canonicalize()) {
        (Ok(first_path), Ok(second_path)) => first_path == second_path,
        _ => false,
    }
}

/// Copy the open database into a new file at `dest`, as one self-contained file
/// that needs no `-wal` beside it.
fn copy_into_new_file(source: &Connection, dest: &Path) -> rusqlite::Result<()> {
    let mut copy = Connection::open(dest)?;
    {
        let backup = Backup::new(source, &mut copy)?;
        let mut attempts_left = 50;
        loop {
            match backup.step(-1)? {
                StepResult::Done => break,
                // Another process holds the database; give it up to 5 seconds.
                _ if attempts_left > 0 => {
                    attempts_left -= 1;
                    std::thread::sleep(Duration::from_millis(100));
                }
                _ => {
                    return Err(rusqlite::Error::SqliteFailure(
                        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
                        Some("database is locked".to_string()),
                    ))
                }
            }
        }
    }
    use_single_file(&copy)
}

/// Fold the `-wal` file into the database and stop using one.
fn use_single_file(conn: &Connection) -> rusqlite::Result<()> {
    conn.query_row("PRAGMA journal_mode = DELETE", [], |_| Ok(()))
}

fn remove_with_sidecars(path: &Path) {
    for suffix in ["", "-journal", "-wal", "-shm"] {
        let _ = std::fs::remove_file(with_suffix(path, suffix));
    }
}

/// Save a complete copy of the live database to `dest`.
///
/// `dest` is only replaced once the copy is finished, so a failed backup leaves
/// an older backup at the same path intact.
pub fn backup_to(conn: &Connection, live_path: &Path, dest: &Path) -> BackupResult<()> {
    if is_same_file(live_path, dest) {
        return Err(
            "That file is the database the app is using now. Choose another name or folder."
                .to_string(),
        );
    }
    // SQLite would replay a leftover -wal file onto the new backup.
    let dest_wal_size = std::fs::metadata(with_suffix(dest, "-wal")).map_or(0, |meta| meta.len());
    if dest_wal_size > 0 {
        return Err(
            "That file is a database with unsaved changes beside it (-wal). Choose another name."
                .to_string(),
        );
    }

    let partial = with_suffix(dest, ".equilibrium-partial");
    remove_with_sidecars(&partial);
    copy_into_new_file(conn, &partial)
        .map_err(|e| e.to_string())
        .and_then(|()| std::fs::rename(&partial, dest).map_err(|e| e.to_string()))
        .inspect_err(|_| remove_with_sidecars(&partial))
}

// ── Restoring ─────────────────────────────────────────────────────────────────

/// Files that carry a restore across the restart. They are named after the
/// database, so a debug build never picks up a restore meant for the real app.
struct RestoreFiles {
    /// The checked copy that becomes the live database.
    staged: PathBuf,
    /// Written last. Holds the file name the current database is moved to.
    marker: PathBuf,
    done: PathBuf,
    failed: PathBuf,
}

impl RestoreFiles {
    fn for_db(db_path: &Path) -> Self {
        Self {
            staged: with_suffix(db_path, ".restore.staged"),
            marker: with_suffix(db_path, ".restore.marker"),
            done: with_suffix(db_path, ".restore.done"),
            failed: with_suffix(db_path, ".restore.failed"),
        }
    }
}

/// Fail unless `conn` is an undamaged Equilibrium database.
fn check_database(conn: &Connection) -> BackupResult<()> {
    let integrity: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|e| format!("Integrity check failed: {e}"))?;
    if integrity != "ok" {
        return Err(format!("Database integrity check failed: {integrity}"));
    }
    for table in REQUIRED_TABLES {
        let exists: bool = conn
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
                [table],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        if !exists {
            return Err(format!("Not an Equilibrium database: missing table '{table}'"));
        }
    }
    Ok(())
}

/// Copy the backup at `source` beside the live database, check it and bring it
/// to the current schema. The live database is not touched: `apply_pending_restore`
/// swaps the copy in on the next launch.
pub fn stage_restore(db_path: &Path, source: &Path) -> BackupResult<()> {
    let files = RestoreFiles::for_db(db_path);
    // Forget an earlier restore first, so its marker can't pick up this copy half-made.
    remove_if_present(&files.marker).map_err(|e| e.to_string())?;
    remove_with_sidecars(&files.staged);

    prepare_staged_copy(&files, source)
        .and_then(|safety_name| {
            std::fs::write(&files.marker, safety_name)
                .map_err(|e| format!("Failed to write restore marker: {e}"))
        })
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&files.marker);
            remove_with_sidecars(&files.staged);
        })
}

/// Returns the file name to keep the current database under.
fn prepare_staged_copy(files: &RestoreFiles, source: &Path) -> BackupResult<String> {
    let candidate = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("Could not open the backup file: {e}"))?;
    copy_into_new_file(&candidate, &files.staged)
        .map_err(|e| format!("Could not read the backup file: {e}"))?;

    let staged = Connection::open(&files.staged).map_err(|e| e.to_string())?;
    check_database(&staged)?;
    // Migrating now means a backup the app can't use is refused here, not at startup.
    super::apply_schema(&staged)
        .and_then(|()| use_single_file(&staged))
        .map_err(|e| format!("Could not update the backup to this version of the app: {e}"))?;

    staged
        .query_row(
            "SELECT strftime('before-restore-%Y-%m-%d-%H%M%S.db', 'now', 'localtime')",
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())
}

fn remove_if_present(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Swap in a staged database file if a restore was requested before the last
/// restart. Must be called **before** `db::init` in `setup()` so nothing holds
/// the live DB file open.
///
/// Never panics. The outcome is left for `take_restore_outcome`. A restore that
/// fails is dropped, not retried on a later launch, where it would replace
/// whatever was entered in between.
pub fn apply_pending_restore(db_path: &Path) {
    let files = RestoreFiles::for_db(db_path);
    let Ok(marker_text) = std::fs::read_to_string(&files.marker) else {
        return;
    };
    // Only a file name is accepted, so the database always stays in its folder.
    let safety_name = Path::new(marker_text.trim()).file_name();

    let outcome = match safety_name {
        Some(name) => swap_in_staged(db_path, &files.staged, &db_path.with_file_name(name)),
        None => Err("The restore request is damaged".to_string()),
    };
    let _ = std::fs::remove_file(&files.done);
    let _ = std::fs::remove_file(&files.failed);
    let _ = match outcome {
        Ok(message) => std::fs::write(&files.done, message),
        Err(message) => std::fs::write(&files.failed, message),
    };
    let _ = std::fs::remove_file(&files.marker);
    remove_with_sidecars(&files.staged);
}

/// Move the live database to `safety_path` and the staged one into its place.
///
/// A crash at any point is safe: the marker is still there, so the next launch
/// runs this again and carries on from the files it finds.
fn swap_in_staged(db_path: &Path, staged: &Path, safety_path: &Path) -> BackupResult<String> {
    let done_message = || {
        if safety_path.exists() {
            let name = safety_path.file_name().unwrap_or_default().to_string_lossy();
            format!("Database restored. Your previous data was kept as {name}")
        } else {
            "Database restored".to_string()
        }
    };

    if !staged.exists() {
        // An earlier launch finished the swap but stopped before cleaning up.
        if safety_path.exists() && db_path.exists() {
            return Ok(done_message());
        }
        put_back(safety_path, db_path);
        return Err("The backup copy is missing. Your data was not changed.".to_string());
    }

    let staged_check = Connection::open_with_flags(staged, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| e.to_string())
        .and_then(|conn| check_database(&conn));
    if let Err(reason) = staged_check {
        put_back(safety_path, db_path);
        return Err(format!("{reason}. Your data was not changed."));
    }

    // Fold recent writes into the main file. If that fails, for example because the
    // live database is damaged, its -wal file is moved along with it below.
    if db_path.exists() {
        if let Ok(live) = Connection::open(db_path) {
            let _ = use_single_file(&live);
        }
    }

    move_database(db_path, safety_path)
        .and_then(|()| std::fs::rename(staged, db_path))
        .map(|()| done_message())
        .map_err(|e| {
            put_back(safety_path, db_path);
            format!("{e}. Your data was not changed.")
        })
}

/// Rename a database and its sidecar files. Skips files that are not there.
fn move_database(from: &Path, to: &Path) -> std::io::Result<()> {
    for suffix in ["", "-wal", "-shm"] {
        let from_file = with_suffix(from, suffix);
        if from_file.exists() {
            std::fs::rename(from_file, with_suffix(to, suffix))?;
        }
    }
    Ok(())
}

/// Undo an unfinished swap: the live database is back where the app looks for it.
fn put_back(safety_path: &Path, db_path: &Path) {
    if safety_path.exists() && !db_path.exists() {
        let _ = move_database(safety_path, db_path);
    }
}

/// The result of the last restore, once: `Ok` or `Err` with a message for the user.
pub fn take_restore_outcome(db_path: &Path) -> Option<BackupResult<String>> {
    let files = RestoreFiles::for_db(db_path);
    let take = |path: &Path| {
        let message = std::fs::read_to_string(path).ok()?;
        let _ = std::fs::remove_file(path);
        Some(message)
    };
    take(&files.done)
        .map(Ok)
        .or_else(|| take(&files.failed).map(Err))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{budgets, init};
    use tempfile::{tempdir, TempDir};

    fn add_budget(conn: &Connection, name: &str) {
        budgets::create_budget(conn, name, "2026-01-01", "2026-01-31", None).unwrap();
    }

    fn budget_names(path: &Path) -> Vec<String> {
        let conn = Connection::open(path).unwrap();
        let mut stmt = conn.prepare("SELECT name FROM budgets ORDER BY id").unwrap();
        let names = stmt.query_map([], |row| row.get(0)).unwrap();
        names.collect::<rusqlite::Result<_>>().unwrap()
    }

    fn create_db(path: &Path, budget: &str) {
        add_budget(&init(path).unwrap(), budget);
    }

    fn file_names(dir: &TempDir) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn safety_copy(dir: &TempDir) -> Option<PathBuf> {
        file_names(dir)
            .into_iter()
            .find(|name| name.starts_with("before-restore-") && name.ends_with(".db"))
            .map(|name| dir.path().join(name))
    }

    // ── backup_to ─────────────────────────────────────────────────────────────

    #[test]
    fn backup_includes_writes_another_reader_keeps_in_the_wal() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        let dest = dir.path().join("backup.db");
        let conn = init(&live).unwrap();
        // An open read transaction stops a checkpoint from finishing.
        let reader = Connection::open(&live).unwrap();
        reader.execute_batch("BEGIN; SELECT count(*) FROM budgets;").unwrap();
        add_budget(&conn, "Written later");

        backup_to(&conn, &live, &dest).unwrap();

        assert_eq!(budget_names(&dest), ["Written later"]);
        assert!(!with_suffix(&dest, "-wal").exists(), "backup must be one file");
    }

    #[test]
    fn backup_refuses_the_live_database() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        let conn = init(&live).unwrap();
        add_budget(&conn, "Keep");

        assert!(backup_to(&conn, &live, &live).is_err());
        assert!(backup_to(&conn, &live, &dir.path().join(".").join("live.db")).is_err());
        #[cfg(unix)]
        {
            let link = dir.path().join("link.db");
            std::os::unix::fs::symlink(&live, &link).unwrap();
            assert!(backup_to(&conn, &live, &link).is_err());
        }
        drop(conn);
        assert_eq!(budget_names(&live), ["Keep"]);
    }

    #[test]
    fn backup_replaces_an_older_backup() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        let dest = dir.path().join("backup.db");
        create_db(&dest, "Old");
        let conn = init(&live).unwrap();
        add_budget(&conn, "New");

        backup_to(&conn, &live, &dest).unwrap();

        assert_eq!(budget_names(&dest), ["New"]);
    }

    #[test]
    fn failed_backup_leaves_no_partial_file() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        let conn = init(&live).unwrap();
        // A folder can't be replaced by a file, so the last step fails.
        let dest = dir.path().join("folder.db");
        std::fs::create_dir(&dest).unwrap();

        assert!(backup_to(&conn, &live, &dest).is_err());
        assert!(!file_names(&dir).iter().any(|name| name.contains("partial")));
    }

    #[test]
    fn backup_refuses_a_destination_with_a_leftover_wal() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        let dest = dir.path().join("backup.db");
        let conn = init(&live).unwrap();
        std::fs::write(with_suffix(&dest, "-wal"), b"frames").unwrap();

        assert!(backup_to(&conn, &live, &dest).is_err());
        assert!(!dest.exists());
    }

    // ── restore ───────────────────────────────────────────────────────────────

    #[test]
    fn restore_swaps_in_the_backup_and_keeps_the_previous_data() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("equilibrium_dev.db");
        let source = dir.path().join("backup.db");
        create_db(&live, "Current");
        create_db(&source, "From backup");

        stage_restore(&live, &source).unwrap();
        assert_eq!(budget_names(&live), ["Current"], "staging must not touch the live file");
        apply_pending_restore(&live);

        assert_eq!(budget_names(&live), ["From backup"]);
        assert_eq!(budget_names(&source), ["From backup"]);
        let safety = safety_copy(&dir).unwrap();
        assert_eq!(budget_names(&safety), ["Current"]);
        let message = take_restore_outcome(&live).unwrap().unwrap();
        assert!(message.contains(safety.file_name().unwrap().to_str().unwrap()));
        assert!(take_restore_outcome(&live).is_none(), "the outcome shows once");
        assert!(!file_names(&dir).iter().any(|name| name.contains(".restore.")));
    }

    #[test]
    fn restore_reads_recent_writes_from_the_backups_wal() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        let source = dir.path().join("source.db");
        create_db(&live, "Current");
        // Still open, so the budget is only in source.db-wal.
        let source_conn = init(&source).unwrap();
        add_budget(&source_conn, "Only in the wal");

        stage_restore(&live, &source).unwrap();
        apply_pending_restore(&live);

        assert_eq!(budget_names(&live), ["Only in the wal"]);
    }

    #[test]
    fn restore_keeps_live_writes_that_are_still_in_the_wal() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        let source = dir.path().join("backup.db");
        create_db(&source, "From backup");
        // The old process exited without closing the database, so its last write is only
        // in the -wal file. Copying the files of an open database leaves the same state,
        // and nothing holds `live` open, which would block the restore on Windows.
        let running = dir.path().join("running.db");
        let running_conn = init(&running).unwrap();
        add_budget(&running_conn, "Just typed");
        for suffix in ["", "-wal"] {
            std::fs::copy(with_suffix(&running, suffix), with_suffix(&live, suffix)).unwrap();
        }
        stage_restore(&live, &source).unwrap();

        apply_pending_restore(&live);

        assert_eq!(budget_names(&live), ["From backup"]);
        assert_eq!(budget_names(&safety_copy(&dir).unwrap()), ["Just typed"]);
    }

    #[test]
    fn damaged_staged_copy_leaves_the_live_database_alone() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        let source = dir.path().join("backup.db");
        create_db(&live, "Current");
        create_db(&source, "From backup");
        stage_restore(&live, &source).unwrap();
        std::fs::write(RestoreFiles::for_db(&live).staged, b"half a file").unwrap();

        apply_pending_restore(&live);

        assert_eq!(budget_names(&live), ["Current"]);
        assert!(take_restore_outcome(&live).unwrap().is_err());
        assert!(!RestoreFiles::for_db(&live).marker.exists(), "must not retry later");
    }

    #[test]
    fn missing_staged_copy_leaves_the_live_database_alone() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        create_db(&live, "Current");
        std::fs::write(RestoreFiles::for_db(&live).marker, "before-restore-1.db").unwrap();

        apply_pending_restore(&live);

        assert_eq!(budget_names(&live), ["Current"]);
        assert!(take_restore_outcome(&live).unwrap().is_err());
    }

    #[test]
    fn restore_resumes_after_a_crash_between_the_two_renames() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        let source = dir.path().join("backup.db");
        create_db(&live, "Current");
        create_db(&source, "From backup");
        stage_restore(&live, &source).unwrap();
        let safety_name = std::fs::read_to_string(RestoreFiles::for_db(&live).marker).unwrap();
        let safety = dir.path().join(safety_name);
        std::fs::rename(&live, &safety).unwrap();

        apply_pending_restore(&live);

        assert_eq!(budget_names(&live), ["From backup"]);
        assert_eq!(budget_names(&safety), ["Current"]);
    }

    #[test]
    fn staging_refuses_other_files() {
        let dir = tempdir().unwrap();
        let live = dir.path().join("live.db");
        create_db(&live, "Current");
        let text_file = dir.path().join("notes.db");
        std::fs::write(&text_file, "this is not a database ".repeat(50)).unwrap();
        let other_db = dir.path().join("other.db");
        Connection::open(&other_db)
            .unwrap()
            .execute_batch("CREATE TABLE songs (id INTEGER);")
            .unwrap();

        for source in [text_file, other_db, dir.path().join("absent.db")] {
            assert!(stage_restore(&live, &source).is_err(), "{source:?} must be refused");
        }

        apply_pending_restore(&live);
        assert_eq!(budget_names(&live), ["Current"]);
        assert!(take_restore_outcome(&live).is_none());
        assert!(!file_names(&dir).iter().any(|name| name.contains(".restore.")));
    }

    #[test]
    fn debug_and_release_databases_do_not_share_a_restore() {
        let dir = tempdir().unwrap();
        let release = dir.path().join("equilibrium.db");
        let debug = dir.path().join("equilibrium_dev.db");
        let source = dir.path().join("backup.db");
        create_db(&release, "Real data");
        create_db(&debug, "Test data");
        create_db(&source, "From backup");

        stage_restore(&debug, &source).unwrap();
        apply_pending_restore(&release);

        assert_eq!(budget_names(&release), ["Real data"]);
        assert!(take_restore_outcome(&release).is_none());
    }
}
