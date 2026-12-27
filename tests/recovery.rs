//! Integration tests for local recovery snapshots and multi-instance safety.
//!
//! Every test works in an isolated `TempDir`; real user settings, recovery
//! snapshots and documents are never touched. Liveness tests use real
//! short-lived child processes: live children are always killed and reaped by
//! `ChildGuard` (including on panic), and dead children are reaped before their
//! PID is used. The add-on Remove/Update test is an isolated filesystem-level
//! simulation at the settings/recovery API level, not a real RustyFiles UI
//! test.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use common::TempDir;
use rustypad::file_io::{LineEnding, TextEncoding};
use rustypad::recovery::{
    RECOVERY_VERSION, RecoveryRecord, TempCleanupReport, cleanup_stale_temps,
    cleanup_stale_temps_in, find_recoverable, find_recoverable_for_process, find_recoverable_in,
    handoff_restore, list_records, process_alive, read_record, remove_record,
    remove_record_checked, write_record, write_record_synced,
};
use rustypad::settings::Settings;

/// A real live child process that is always killed and reaped exactly once,
/// including when a test fails.
struct ChildGuard {
    child: Option<Child>,
    pid: u32,
}

impl ChildGuard {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn terminate(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        self.terminate();
    }
}

/// Spawns a harmless sleeper that stays alive for the duration of a test.
fn spawn_sleeper() -> ChildGuard {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("ping");
        command.args(["-n", "30", "127.0.0.1"]);
        command
    } else {
        let mut command = Command::new("sleep");
        command.arg("30");
        command
    };
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn live child process");
    let pid = child.id();
    let guard = ChildGuard {
        child: Some(child),
        pid,
    };
    assert!(
        process_alive(pid),
        "fresh child process {pid} must be reported alive"
    );
    guard
}

/// Spawns a short-lived child, reaps it, and returns its now-dead PID.
fn dead_pid() -> u32 {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "exit", "0"]);
        command
    } else {
        let mut command = Command::new("sh");
        command.args(["-c", "exit 0"]);
        command
    };
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn short-lived child process");
    let pid = child.id();
    child.wait().expect("reap short-lived child process");
    assert!(
        !process_alive(pid),
        "reaped child process {pid} must be reported dead"
    );
    pid
}

fn record(pid: u32, stamp: u64, saved_at_ms: u64, text: &str) -> RecoveryRecord {
    RecoveryRecord {
        version: RECOVERY_VERSION,
        pid,
        stamp,
        saved_at_ms,
        original_path: Some(r"C:\Notes\черновик.txt".to_string()),
        encoding: TextEncoding::Utf8Bom,
        line_ending: LineEnding::Crlf,
        text: text.to_string(),
    }
}

fn temp_path_in(dir: &Path, record: &RecoveryRecord) -> PathBuf {
    record.path_in(dir).with_extension("json.tmp")
}

fn write_temp(dir: &Path, record: &RecoveryRecord) -> PathBuf {
    fs::create_dir_all(dir).expect("create recovery directory");
    let path = temp_path_in(dir, record);
    fs::write(&path, serde_json::to_vec(record).expect("serialize record"))
        .expect("write temporary snapshot");
    path
}

/// Every regular file in `dir`, keyed by name, for byte-identical comparisons.
fn snapshot_files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(dir)
        .expect("read recovery directory")
        .flatten()
        .map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let bytes = fs::read(entry.path()).expect("read file in recovery directory");
            (name, bytes)
        })
        .collect()
}

/// Writes corrupt, future-version, name/record-mismatched and unrelated files
/// that must always be ignored and left byte-identical.
fn write_isolation_extras(recovery_dir: &Path) -> Vec<PathBuf> {
    fs::create_dir_all(recovery_dir).expect("create recovery directory");
    let corrupt = recovery_dir.join("recovery-8101-1.json");
    fs::write(&corrupt, b"{ this is not valid json").unwrap();
    let mut future = record(8102, 1, 9_000, "future marker text");
    future.version = 99;
    let future_path = future.path_in(recovery_dir);
    fs::write(&future_path, serde_json::to_vec(&future).unwrap()).unwrap();
    let mismatch = record(8103, 7, 9_500, "mismatched record marker text");
    let mismatch_path = recovery_dir.join("recovery-8103-8.json");
    fs::write(&mismatch_path, serde_json::to_vec(&mismatch).unwrap()).unwrap();
    // Uppercase extension: ignored by read/list/find/cleanup and preserved by
    // record-targeted removal of an offered snapshot (case-insensitive
    // filesystems alias it with the lowercase canonical name only when the
    // exact same pid/stamp is targeted).
    let uppercase = record(8104, 1, 9_600, "uppercase extension marker text");
    let uppercase_path = recovery_dir.join("recovery-8104-1.JSON");
    fs::write(&uppercase_path, serde_json::to_vec(&uppercase).unwrap()).unwrap();
    let unrelated = recovery_dir.join("notes.txt");
    fs::write(&unrelated, b"unrelated marker file").unwrap();
    vec![
        corrupt,
        future_path,
        mismatch_path,
        uppercase_path,
        unrelated,
    ]
}

#[test]
fn process_alive_reports_current_terminated_and_invalid_pids() {
    assert!(process_alive(std::process::id()));
    assert!(!process_alive(0));
    assert!(!process_alive(u32::MAX));

    let mut sleeper = spawn_sleeper();
    assert!(process_alive(sleeper.pid()));
    sleeper.terminate();
    assert!(!process_alive(sleeper.pid()));
}

#[test]
fn list_records_orders_newest_first_and_breaks_ties_deterministically() {
    let dir = TempDir::new("list-order");
    let recovery_dir = dir.join("recovery");
    let tie_low_stamp = record(300, 5, 1_000, "tie low stamp marker");
    let tie_high_stamp = record(100, 20, 1_000, "tie high stamp marker");
    let newest = record(400, 1, 2_000, "newest marker");
    let tie_mid_stamp = record(200, 9, 1_000, "tie mid stamp marker");
    for item in [&tie_low_stamp, &tie_mid_stamp, &newest, &tie_high_stamp] {
        write_record(&recovery_dir, item).unwrap();
    }

    assert_eq!(
        list_records(&recovery_dir),
        vec![newest, tie_high_stamp, tie_mid_stamp, tie_low_stamp]
    );

    let missing = dir.join("missing-recovery-dir");
    assert!(list_records(&missing).is_empty());
    assert_eq!(find_recoverable_in(&missing, |_| false), None);
}

#[test]
fn multiple_instances_offer_only_newest_non_empty_dead_snapshot() {
    let dir = TempDir::new("multi-instance");
    let recovery_dir = dir.join("recovery");
    let own_pid = std::process::id();
    let live_one = spawn_sleeper();
    let mut live_two = spawn_sleeper();
    let dead_old_pid = dead_pid();
    let dead_new_pid = dead_pid();
    assert_ne!(live_one.pid(), live_two.pid());

    let dead_old = record(dead_old_pid, 1, 1_000, "older dead marker text");
    let dead_new = record(dead_new_pid, 2, 2_000, "newest dead marker text");
    let live_one_record = record(live_one.pid(), 1, 3_000, "live one marker text");
    let live_two_record = record(live_two.pid(), 1, 4_000, "live two marker text");
    let empty_dead = record(dead_new_pid, 9, 5_000, "");
    let own_record = record(own_pid, 1, 6_000, "own process marker text");
    for item in [
        &dead_old,
        &dead_new,
        &live_one_record,
        &live_two_record,
        &empty_dead,
        &own_record,
    ] {
        write_record(&recovery_dir, item).unwrap();
    }

    assert_eq!(
        list_records(&recovery_dir),
        vec![
            own_record.clone(),
            empty_dead.clone(),
            live_two_record.clone(),
            live_one_record.clone(),
            dead_new.clone(),
            dead_old.clone(),
        ]
    );

    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, process_alive),
        Some(dead_new.clone())
    );
    assert_eq!(find_recoverable(&recovery_dir), Some(dead_new.clone()));
    assert_eq!(
        find_recoverable_in(&recovery_dir, process_alive),
        Some(dead_new.clone())
    );
    // The own PID is excluded even when a liveness predicate claims nobody is
    // alive, and an empty snapshot is never offered.
    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, |_| false),
        Some(live_two_record.clone())
    );
    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, |_| true),
        None
    );
    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, |pid| {
            pid == live_one.pid() || pid == live_two.pid()
        }),
        Some(dead_new.clone())
    );

    // Kill the newer live child: its snapshot becomes offered while the live
    // sibling is still excluded.
    live_two.terminate();
    assert!(!process_alive(live_two.pid()));
    assert!(process_alive(live_one.pid()));
    let offered = find_recoverable_for_process(&recovery_dir, own_pid, process_alive)
        .expect("dead child snapshot should now be offered");
    assert_eq!(offered, live_two_record);
    assert_eq!(offered.pid, live_two.pid());
    assert_ne!(offered.pid, live_one.pid());
    assert_ne!(offered.pid, own_pid);
    assert_eq!(offered.text, "live two marker text");
    assert_eq!(
        find_recoverable(&recovery_dir),
        Some(live_two_record.clone())
    );
    assert!(
        process_alive(live_one.pid()),
        "the live sibling remains alive and must stay excluded"
    );
}

#[test]
fn discard_checked_removal_deletes_only_offered_snapshot_and_preserves_everything_else() {
    let dir = TempDir::new("discard-isolation");
    let recovery_dir = dir.join("recovery");
    let own_pid = std::process::id();
    let live = spawn_sleeper();
    let dead_offered_pid = dead_pid();
    let dead_sibling_pid = dead_pid();

    let offered = record(dead_offered_pid, 11, 2_000, "offered dead marker text");
    let live_sibling = record(live.pid(), 1, 5_000, "live sibling marker text");
    let dead_sibling = record(dead_sibling_pid, 7, 1_000, "dead sibling marker text");
    let offered_path = write_record(&recovery_dir, &offered).unwrap();
    let live_path = write_record(&recovery_dir, &live_sibling).unwrap();
    let dead_path = write_record(&recovery_dir, &dead_sibling).unwrap();
    let extras = write_isolation_extras(&recovery_dir);

    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, process_alive),
        Some(offered.clone())
    );
    assert_eq!(find_recoverable(&recovery_dir), Some(offered.clone()));

    let mut before = snapshot_files(&recovery_dir);
    let offered_name = offered_path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert!(before.contains_key(&offered_name));

    assert!(remove_record_checked(&recovery_dir, &offered).unwrap());
    assert!(!offered_path.exists());
    assert!(
        !remove_record_checked(&recovery_dir, &offered).unwrap(),
        "second removal reports nothing was removed"
    );

    before.remove(&offered_name);
    assert_eq!(
        snapshot_files(&recovery_dir),
        before,
        "live sibling, dead sibling, corrupt, future, mismatched and unrelated files must stay byte-identical"
    );
    for path in [&live_path, &dead_path].into_iter().chain(extras.iter()) {
        assert!(path.is_file(), "{} must remain", path.display());
    }

    // The next offered snapshot is the dead sibling; invalid files stay ignored.
    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, process_alive),
        Some(dead_sibling.clone())
    );
    assert_eq!(find_recoverable(&recovery_dir), Some(dead_sibling.clone()));
}

#[test]
fn handoff_restore_removes_only_offered_source_and_preserves_everything_else() {
    let dir = TempDir::new("handoff-isolation");
    let recovery_dir = dir.join("recovery");
    let own_pid = std::process::id();
    let live = spawn_sleeper();
    let dead_offered_pid = dead_pid();
    let dead_sibling_pid = dead_pid();

    let offered = record(dead_offered_pid, 11, 2_000, "offered source marker text");
    let live_sibling = record(live.pid(), 1, 5_000, "live sibling marker text");
    let dead_sibling = record(dead_sibling_pid, 7, 1_000, "dead sibling marker text");
    write_record(&recovery_dir, &offered).unwrap();
    let live_path = write_record(&recovery_dir, &live_sibling).unwrap();
    write_record(&recovery_dir, &dead_sibling).unwrap();
    let extras = write_isolation_extras(&recovery_dir);

    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, process_alive),
        Some(offered.clone())
    );
    assert_eq!(find_recoverable(&recovery_dir), Some(offered.clone()));

    let mut before = snapshot_files(&recovery_dir);
    let source_path = offered.path_in(&recovery_dir);
    let source_name = source_path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert!(before.contains_key(&source_name));

    let new_record = RecoveryRecord::new(
        4_242,
        None,
        offered.encoding,
        offered.line_ending,
        offered.text.clone(),
    );
    assert_eq!(new_record.pid, own_pid);
    let handoff = handoff_restore(&recovery_dir, &offered, &new_record).unwrap();
    assert!(handoff.source_removed);
    assert!(
        !handoff.source_cleanup_error,
        "a removed source is not a cleanup error"
    );
    assert_eq!(handoff.new_path, new_record.path_in(&recovery_dir));
    assert!(!source_path.exists());
    assert_eq!(read_record(&handoff.new_path), Some(new_record.clone()));
    assert_eq!(new_record.original_path, None);

    before.remove(&source_name);
    let new_name = handoff
        .new_path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    before.insert(new_name, fs::read(&handoff.new_path).unwrap());
    assert_eq!(
        snapshot_files(&recovery_dir),
        before,
        "handoff may only replace the offered source with the new snapshot"
    );
    assert!(
        snapshot_files(&recovery_dir)
            .keys()
            .all(|name| !name.ends_with(".tmp")),
        "no temporary file may remain"
    );
    for path in [&live_path].into_iter().chain(extras.iter()) {
        assert!(path.is_file(), "{} must remain", path.display());
    }

    // The new snapshot belongs to this live process, so only the dead sibling
    // is offered next; the live sibling is still skipped.
    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, process_alive),
        Some(dead_sibling.clone())
    );
    assert_eq!(find_recoverable(&recovery_dir), Some(dead_sibling.clone()));
}

#[test]
fn forced_kill_immediately_after_restore_keeps_restored_snapshot() {
    let dir = TempDir::new("post-restore-kill");
    let recovery_dir = dir.join("recovery");
    let own_pid = std::process::id();
    let dead_owner_pid = dead_pid();
    let source = RecoveryRecord {
        version: RECOVERY_VERSION,
        pid: dead_owner_pid,
        stamp: 77,
        saved_at_ms: 1_000,
        original_path: Some(r"C:\Notes\черновик.txt".to_string()),
        encoding: TextEncoding::Utf8Bom,
        line_ending: LineEnding::Lf,
        text: "recovered marker text\nвторая строка 😀\n".to_string(),
    };
    let source_path = write_record(&recovery_dir, &source).unwrap();

    let mut restored_process = spawn_sleeper();
    let restored = RecoveryRecord {
        version: RECOVERY_VERSION,
        pid: restored_process.pid(),
        stamp: 501,
        saved_at_ms: 2_000,
        original_path: None,
        encoding: source.encoding,
        line_ending: source.line_ending,
        text: source.text.clone(),
    };
    assert_eq!(find_recoverable(&recovery_dir), Some(source.clone()));

    let handoff = handoff_restore(&recovery_dir, &source, &restored).unwrap();
    assert!(handoff.source_removed);
    assert!(
        !handoff.source_cleanup_error,
        "a removed source is not a cleanup error"
    );
    assert_eq!(handoff.new_path, restored.path_in(&recovery_dir));

    // Forced termination immediately after Restore, with no further app writes.
    restored_process.terminate();
    assert!(!process_alive(restored_process.pid()));

    assert!(
        handoff.new_path.is_file(),
        "the restored snapshot must already be on disk"
    );
    assert_eq!(read_record(&handoff.new_path), Some(restored.clone()));
    assert!(!source_path.exists(), "the source snapshot was handed off");
    let found = find_recoverable_for_process(&recovery_dir, own_pid, process_alive)
        .expect("restored snapshot must be offered once the restored process is killed");
    assert_eq!(found, restored);
    assert_eq!(found.pid, restored_process.pid());
    assert_eq!(found.text, source.text);
    assert_eq!(found.original_path, None);
    assert_eq!(found.encoding, source.encoding);
    assert_eq!(found.line_ending, source.line_ending);
    assert_eq!(find_recoverable(&recovery_dir), Some(restored.clone()));
    assert!(
        fs::read_dir(&recovery_dir)
            .unwrap()
            .flatten()
            .all(|entry| !entry.file_name().to_string_lossy().ends_with(".tmp")),
        "no temporary file may remain"
    );
}

#[test]
fn handoff_reports_source_not_removed_when_source_is_missing_or_blocked() {
    let dir = TempDir::new("handoff-source-kept");
    let recovery_dir = dir.join("recovery");
    let dead_owner_pid = dead_pid();

    // Missing source: the handoff still writes the new snapshot and reports
    // that the source was not removed.
    let missing_source = record(dead_owner_pid, 1, 1_000, "missing source marker text");
    let missing_source_path = write_record(&recovery_dir, &missing_source).unwrap();
    fs::remove_file(&missing_source_path).unwrap();
    let new_after_missing = RecoveryRecord::new(
        9_001,
        None,
        missing_source.encoding,
        missing_source.line_ending,
        "restored marker text".to_string(),
    );
    let handoff = handoff_restore(&recovery_dir, &missing_source, &new_after_missing).unwrap();
    assert!(!handoff.source_removed);
    assert!(
        !handoff.source_cleanup_error,
        "a missing source is a benign non-removal, not a cleanup I/O error"
    );
    assert_eq!(handoff.new_path, new_after_missing.path_in(&recovery_dir));
    assert_eq!(
        read_record(&handoff.new_path),
        Some(new_after_missing.clone())
    );
    assert!(!missing_source_path.exists());
    assert!(!temp_path_in(&recovery_dir, &new_after_missing).exists());

    // A blocked/unreadable source path (a directory): the new snapshot is
    // still written, the source path is left untouched, and the handoff does
    // not fail the restore.
    let blocked_source = record(dead_owner_pid, 2, 2_000, "blocked source marker text");
    let blocked_source_path = blocked_source.path_in(&recovery_dir);
    fs::create_dir_all(&blocked_source_path).unwrap();
    let new_after_blocked = RecoveryRecord::new(
        9_002,
        None,
        blocked_source.encoding,
        blocked_source.line_ending,
        "second restored marker text".to_string(),
    );
    let handoff = handoff_restore(&recovery_dir, &blocked_source, &new_after_blocked).unwrap();
    assert!(!handoff.source_removed);
    assert!(
        handoff.source_cleanup_error,
        "an unreadable/blocked source path is a source cleanup I/O error"
    );
    assert!(
        blocked_source_path.is_dir(),
        "the blocked source path must be left untouched"
    );
    assert_eq!(handoff.new_path, new_after_blocked.path_in(&recovery_dir));
    assert_eq!(
        read_record(&handoff.new_path),
        Some(new_after_blocked.clone())
    );
    assert!(!temp_path_in(&recovery_dir, &new_after_blocked).exists());

    // An already replaced source (same session path, newer content): benign
    // non-removal, the replaced snapshot stays untouched.
    let offered = record(dead_owner_pid, 3, 3_000, "original source marker text");
    let offered_path = write_record(&recovery_dir, &offered).unwrap();
    let replaced = record(dead_owner_pid, 3, 4_000, "replaced source marker text");
    write_record(&recovery_dir, &replaced).unwrap();
    let new_after_replaced = RecoveryRecord::new(
        9_003,
        None,
        offered.encoding,
        offered.line_ending,
        "third restored marker text".to_string(),
    );
    let handoff = handoff_restore(&recovery_dir, &offered, &new_after_replaced).unwrap();
    assert!(!handoff.source_removed);
    assert!(
        !handoff.source_cleanup_error,
        "a replaced source is a benign non-removal, not a cleanup I/O error"
    );
    assert_eq!(read_record(&offered_path), Some(replaced));
    assert_eq!(handoff.new_path, new_after_replaced.path_in(&recovery_dir));
    assert_eq!(
        read_record(&handoff.new_path),
        Some(new_after_replaced.clone())
    );
    assert!(!temp_path_in(&recovery_dir, &new_after_replaced).exists());
    assert!(
        fs::read_dir(&recovery_dir)
            .unwrap()
            .flatten()
            .all(|entry| !entry.file_name().to_string_lossy().ends_with(".tmp")),
        "no temporary file may remain"
    );
}

#[test]
fn handoff_rejects_empty_text_and_colliding_destination_before_disk() {
    let dir = TempDir::new("handoff-reject");
    let recovery_dir = dir.join("recovery");
    let own_pid = std::process::id();
    let dead_owner_pid = dead_pid();
    let source = record(dead_owner_pid, 7, 1_000, "source marker text");
    let source_path = write_record(&recovery_dir, &source).unwrap();
    let before = snapshot_files(&recovery_dir);

    let empty_new = RecoveryRecord::new(
        8_001,
        None,
        source.encoding,
        source.line_ending,
        String::new(),
    );
    let error = handoff_restore(&recovery_dir, &source, &empty_new).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);

    let empty_source = record(dead_owner_pid, 8, 1_000, "");
    let valid_new = record(own_pid, 8_002, 2_000, "valid new marker text");
    let error = handoff_restore(&recovery_dir, &empty_source, &valid_new).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);

    let colliding = record(source.pid, source.stamp, 3_000, "colliding marker text");
    let error = handoff_restore(&recovery_dir, &source, &colliding).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);

    assert_eq!(
        snapshot_files(&recovery_dir),
        before,
        "rejected handoffs must not touch the disk"
    );
    assert_eq!(read_record(&source_path), Some(source));
}

#[test]
fn handoff_write_failure_keeps_source_intact_and_retry_succeeds() {
    let dir = TempDir::new("handoff-write-error");
    let recovery_dir = dir.join("recovery");
    let dead_owner_pid = dead_pid();
    let source = record(
        dead_owner_pid,
        1,
        1_000,
        "source marker text must survive failed restore",
    );
    let source_path = write_record(&recovery_dir, &source).unwrap();
    let source_bytes = fs::read(&source_path).unwrap();
    let new_record = RecoveryRecord::new(
        9_100,
        None,
        source.encoding,
        source.line_ending,
        source.text.clone(),
    );
    let final_path = new_record.path_in(&recovery_dir);
    let temp_path = temp_path_in(&recovery_dir, &new_record);

    // A directory at the final destination blocks the atomic rename.
    fs::create_dir_all(&final_path).unwrap();
    assert!(handoff_restore(&recovery_dir, &source, &new_record).is_err());
    assert_eq!(fs::read(&source_path).unwrap(), source_bytes);
    let still_source = read_record(&source_path).expect("source snapshot must stay readable");
    assert_eq!(still_source, source);
    assert_eq!(
        still_source.text,
        "source marker text must survive failed restore"
    );
    assert!(final_path.is_dir());
    assert!(
        !temp_path.exists(),
        "the temporary file must be removed after the failed rename"
    );
    fs::remove_dir_all(&final_path).unwrap();

    // A directory at the temporary path blocks creating the new snapshot.
    fs::create_dir_all(&temp_path).unwrap();
    assert!(handoff_restore(&recovery_dir, &source, &new_record).is_err());
    assert_eq!(fs::read(&source_path).unwrap(), source_bytes);
    assert_eq!(read_record(&source_path), Some(source.clone()));
    assert!(
        !final_path.exists(),
        "no new snapshot may appear when writing fails"
    );
    assert!(
        temp_path.is_dir(),
        "the blocking directory is not silently removed"
    );
    fs::remove_dir_all(&temp_path).unwrap();

    // After removing the blockers the same handoff succeeds.
    let handoff = handoff_restore(&recovery_dir, &source, &new_record).unwrap();
    assert!(handoff.source_removed);
    assert!(
        !handoff.source_cleanup_error,
        "retried handoff removes the source without a cleanup error"
    );
    assert_eq!(handoff.new_path, final_path);
    assert!(!source_path.exists());
    assert_eq!(read_record(&final_path), Some(new_record));
    assert!(!temp_path.exists());
    assert_eq!(snapshot_files(&recovery_dir).len(), 1);
}

#[test]
fn write_record_fails_when_recovery_dir_path_is_blocked_by_a_file() {
    let dir = TempDir::new("blocked-recovery-dir");
    let blocker = dir.join("recovery-blocked-by-file");
    let blocker_bytes = b"blocking marker file, not a directory";
    fs::write(&blocker, blocker_bytes).unwrap();
    let record = record(std::process::id(), 1, 1_000, "blocked write marker text");

    assert!(write_record(&blocker, &record).is_err());
    assert!(write_record_synced(&blocker, &record).is_err());
    assert!(blocker.is_file());
    assert_eq!(fs::read(&blocker).unwrap(), blocker_bytes);
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        1,
        "no snapshot or temporary file may appear beside the blocker"
    );
}

#[test]
fn remove_record_and_checked_removal_report_directory_and_missing_paths() {
    let dir = TempDir::new("remove-errors");
    let recovery_dir = dir.join("recovery");
    let blocked = record(
        std::process::id(),
        1,
        1_000,
        "directory at snapshot path marker",
    );
    let blocked_path = blocked.path_in(&recovery_dir);
    fs::create_dir_all(&blocked_path).unwrap();

    assert!(remove_record_checked(&recovery_dir, &blocked).is_err());
    assert!(
        blocked_path.is_dir(),
        "the directory is not removed on checked-removal error"
    );
    assert!(remove_record(&blocked_path).is_err());
    assert!(
        blocked_path.is_dir(),
        "the directory is not removed on remove_record error"
    );

    let missing_path = recovery_dir.join("recovery-999-1.json");
    assert!(remove_record(&missing_path).is_ok());
    let missing_record = record(999, 1, 1_000, "missing marker");
    assert!(!remove_record_checked(&recovery_dir, &missing_record).unwrap());
    let remaining: Vec<PathBuf> = fs::read_dir(&recovery_dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    assert_eq!(remaining, vec![blocked_path]);
}

#[cfg(windows)]
#[test]
fn stale_temp_cleanup_counts_blocked_promotion_and_removal_as_failures() {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 0x1;

    let dir = TempDir::new("cleanup-failure");
    let recovery_dir = dir.join("recovery");
    let dead_owner_pid = dead_pid();
    let own_pid = std::process::id();

    // Promotion blocked: the dead owner's complete temp can be read, but its
    // rename fails with a sharing violation while a handle lacks delete
    // sharing.
    let promote_record = record(dead_owner_pid, 1, 1_000, "blocked promotion marker text");
    let promote_temp = write_temp(&recovery_dir, &promote_record);
    let promote_final = promote_record.path_in(&recovery_dir);
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&promote_temp)
        .unwrap();
    let report = cleanup_stale_temps_in(&recovery_dir, own_pid, process_alive);
    assert_eq!(
        report,
        TempCleanupReport {
            promoted: 0,
            removed: 0,
            failed: 1,
        }
    );
    assert!(promote_temp.is_file());
    assert!(!promote_final.exists());
    drop(lock);
    let report = cleanup_stale_temps_in(&recovery_dir, own_pid, process_alive);
    assert_eq!(
        report,
        TempCleanupReport {
            promoted: 1,
            removed: 0,
            failed: 0,
        }
    );
    assert!(!promote_temp.exists());
    assert_eq!(read_record(&promote_final), Some(promote_record));

    // Redundant-temp removal blocked: reading the temp succeeds, deleting it
    // fails with a sharing violation.
    let final_record = record(dead_owner_pid, 2, 5_000, "newer final marker text");
    let final_path = write_record(&recovery_dir, &final_record).unwrap();
    let redundant_record = record(dead_owner_pid, 2, 4_000, "redundant temp marker text");
    let redundant_temp = write_temp(&recovery_dir, &redundant_record);
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&redundant_temp)
        .unwrap();
    let report = cleanup_stale_temps_in(&recovery_dir, own_pid, process_alive);
    assert_eq!(
        report,
        TempCleanupReport {
            promoted: 0,
            removed: 0,
            failed: 1,
        }
    );
    assert!(redundant_temp.is_file());
    assert_eq!(read_record(&final_path), Some(final_record.clone()));
    drop(lock);
    let report = cleanup_stale_temps_in(&recovery_dir, own_pid, process_alive);
    assert_eq!(
        report,
        TempCleanupReport {
            promoted: 0,
            removed: 1,
            failed: 0,
        }
    );
    assert!(!redundant_temp.exists());
    assert_eq!(read_record(&final_path), Some(final_record));
}

#[test]
fn corrupt_truncated_future_mismatched_and_noncanonical_snapshots_are_ignored_and_preserved() {
    let dir = TempDir::new("corrupt-snapshots");
    let recovery_dir = dir.join("recovery");
    let own_pid = std::process::id();
    fs::create_dir_all(&recovery_dir).unwrap();

    let corrupt_path = recovery_dir.join("recovery-9001-1.json");
    fs::write(&corrupt_path, b"{ not json").unwrap();

    let truncated_record = record(9001, 2, 2_000, "truncated marker text");
    let truncated_full = serde_json::to_vec(&truncated_record).unwrap();
    let truncated_path = truncated_record.path_in(&recovery_dir);
    fs::write(&truncated_path, &truncated_full[..truncated_full.len() / 2]).unwrap();

    let mut future = record(9001, 3, 3_000, "future marker text");
    future.version = 99;
    let future_path = future.path_in(&recovery_dir);
    fs::write(&future_path, serde_json::to_vec(&future).unwrap()).unwrap();

    let pid_mismatch_record = record(9002, 4, 4_000, "pid mismatch marker text");
    let pid_mismatch_path = recovery_dir.join("recovery-9003-4.json");
    fs::write(
        &pid_mismatch_path,
        serde_json::to_vec(&pid_mismatch_record).unwrap(),
    )
    .unwrap();

    let stamp_mismatch_record = record(9004, 5, 5_000, "stamp mismatch marker text");
    let stamp_mismatch_path = recovery_dir.join("recovery-9004-6.json");
    fs::write(
        &stamp_mismatch_path,
        serde_json::to_vec(&stamp_mismatch_record).unwrap(),
    )
    .unwrap();

    let non_canonical_bytes = serde_json::to_vec(&record(
        9005,
        7,
        6_000,
        "valid JSON under a non-canonical name",
    ))
    .unwrap();
    let non_canonical_names = [
        "recovery-09005-7.json",
        "recovery-9005-07.json",
        "recovery-9005-7-7.json",
        "recovery-9005-+7.json",
        "recovery-09005-07.JSON",
    ];
    let mut non_canonical_paths = Vec::new();
    for name in non_canonical_names {
        let path = recovery_dir.join(name);
        fs::write(&path, &non_canonical_bytes).unwrap();
        non_canonical_paths.push(path);
    }
    // Uppercase extension with a distinct pid/stamp so the canonical lowercase
    // path used by checked removal does not alias it on case-insensitive
    // filesystems.
    let uppercase_record = record(9006, 7, 6_000, "valid JSON under uppercase extension");
    let uppercase_path = recovery_dir.join("recovery-9006-7.JSON");
    fs::write(
        &uppercase_path,
        serde_json::to_vec(&uppercase_record).unwrap(),
    )
    .unwrap();
    non_canonical_paths.push(uppercase_path);

    let unrelated_path = recovery_dir.join("notes.txt");
    fs::write(&unrelated_path, b"unrelated marker file").unwrap();

    // A partial temp from a dead owner is preserved.
    let dead_owner_pid = dead_pid();
    let partial_temp = temp_path_in(
        &recovery_dir,
        &record(dead_owner_pid, 1, 1_000, "partial temp marker"),
    );
    fs::write(&partial_temp, b"{\"version\":1").unwrap();

    // A corrupt final and a future-version final beside complete valid
    // dead-owner temps: both files must be preserved.
    let corrupt_final_record = record(dead_owner_pid, 10, 1_000, "corrupt final marker");
    let corrupt_final_path = corrupt_final_record.path_in(&recovery_dir);
    fs::write(&corrupt_final_path, b"{ not json").unwrap();
    let temp_beside_corrupt = record(dead_owner_pid, 10, 5_000, "valid temp beside corrupt final");
    let valid_temp_beside_corrupt = write_temp(&recovery_dir, &temp_beside_corrupt);

    let mut future_final = record(dead_owner_pid, 11, 1_000, "future final marker");
    future_final.version = 99;
    let future_final_path = future_final.path_in(&recovery_dir);
    fs::write(
        &future_final_path,
        serde_json::to_vec(&future_final).unwrap(),
    )
    .unwrap();
    let temp_beside_future = record(dead_owner_pid, 11, 5_000, "valid temp beside future final");
    let valid_temp_beside_future = write_temp(&recovery_dir, &temp_beside_future);
    assert!(valid_temp_beside_corrupt.is_file());
    assert!(valid_temp_beside_future.is_file());

    for path in [
        &corrupt_path,
        &truncated_path,
        &future_path,
        &pid_mismatch_path,
        &stamp_mismatch_path,
        &corrupt_final_path,
        &future_final_path,
    ] {
        assert_eq!(
            read_record(path),
            None,
            "{} must be ignored",
            path.display()
        );
    }
    for path in &non_canonical_paths {
        assert_eq!(
            read_record(path.as_path()),
            None,
            "{} must be ignored",
            path.display()
        );
    }

    assert!(
        list_records(&recovery_dir).is_empty(),
        "no invalid snapshot may be listed"
    );
    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, |_| false),
        None
    );
    assert_eq!(find_recoverable_in(&recovery_dir, |_| false), None);
    assert_eq!(find_recoverable(&recovery_dir), None);

    let before = snapshot_files(&recovery_dir);
    let report = cleanup_stale_temps_in(&recovery_dir, own_pid, process_alive);
    assert_eq!(report, TempCleanupReport::default());
    assert_eq!(
        snapshot_files(&recovery_dir),
        before,
        "cleanup must preserve every invalid file and both valid temps beside unknown finals"
    );

    // Checked removal claims the same names or payloads and must leave every
    // byte untouched.
    let claimed_corrupt = record(9001, 1, 0, "claimed corrupt");
    let claimed_truncated = record(9001, 2, 0, "claimed truncated");
    let claimed_pid_mismatch = record(9003, 4, 4_000, "claimed pid mismatch");
    let claimed_stamp_mismatch = record(9004, 6, 5_000, "claimed stamp mismatch");
    let claimed_non_canonical = record(9005, 7, 6_000, "valid JSON under a non-canonical name");
    let claimed_uppercase = record(9006, 7, 0, "stale claim for uppercase alias");
    assert!(!remove_record_checked(&recovery_dir, &claimed_corrupt).unwrap());
    assert!(!remove_record_checked(&recovery_dir, &claimed_truncated).unwrap());
    assert!(!remove_record_checked(&recovery_dir, &future).unwrap());
    assert!(!remove_record_checked(&recovery_dir, &claimed_pid_mismatch).unwrap());
    assert!(!remove_record_checked(&recovery_dir, &claimed_stamp_mismatch).unwrap());
    assert!(!remove_record_checked(&recovery_dir, &claimed_non_canonical).unwrap());
    assert!(!remove_record_checked(&recovery_dir, &claimed_uppercase).unwrap());
    assert_eq!(
        snapshot_files(&recovery_dir),
        before,
        "checked removal must not delete corrupt, future, mismatched or non-canonical files"
    );
}

#[test]
fn stale_temp_cleanup_promotes_dead_temps_and_preserves_live_invalid_and_unrelated_files() {
    let dir = TempDir::new("cleanup-matrix");
    let recovery_dir = dir.join("recovery");
    let own_pid = std::process::id();
    let live = spawn_sleeper();
    let dead_owner_pid = dead_pid();

    // 1. Complete dead-owner temp without a final -> promoted.
    let promote_only = record(
        dead_owner_pid,
        1,
        1_000,
        "dead temp without final marker text",
    );
    let promote_only_temp = write_temp(&recovery_dir, &promote_only);
    let promote_only_final = promote_only.path_in(&recovery_dir);

    // 2. Complete dead-owner temp older than a valid final -> removed.
    let newer_final = record(dead_owner_pid, 2, 5_000, "newer valid final marker text");
    let newer_final_path = write_record(&recovery_dir, &newer_final).unwrap();
    let older_temp_record = record(dead_owner_pid, 2, 4_000, "redundant older temp marker text");
    let older_temp = write_temp(&recovery_dir, &older_temp_record);

    // 3. Complete dead-owner temp newer than a valid final -> promoted over it.
    let stale_final = record(dead_owner_pid, 3, 3_000, "stale final marker text");
    let stale_final_path = write_record(&recovery_dir, &stale_final).unwrap();
    let newer_temp_record = record(
        dead_owner_pid,
        3,
        8_000,
        "newer dead temp replaces final marker text",
    );
    let newer_temp = write_temp(&recovery_dir, &newer_temp_record);

    // 4. Own-PID and live-child complete temps -> preserved.
    let own_temp_record = record(own_pid, 1, 9_000, "own temp must stay marker text");
    let own_temp = write_temp(&recovery_dir, &own_temp_record);
    let live_temp_record = record(
        live.pid(),
        1,
        9_500,
        "live child temp must stay marker text",
    );
    let live_temp = write_temp(&recovery_dir, &live_temp_record);

    // 5. Partial, empty, future-version and mismatched dead-owner temps -> preserved.
    let partial_name = format!("recovery-{dead_owner_pid}-20.json.tmp");
    let partial_temp = recovery_dir.join(partial_name);
    let partial_full =
        serde_json::to_vec(&record(dead_owner_pid, 20, 9_000, "partial marker")).unwrap();
    fs::write(&partial_temp, &partial_full[..partial_full.len() / 2]).unwrap();

    let empty_temp_record = record(dead_owner_pid, 21, 9_000, "");
    let empty_temp = write_temp(&recovery_dir, &empty_temp_record);

    let mut future_temp_record = record(dead_owner_pid, 22, 9_000, "future temp marker text");
    future_temp_record.version = 99;
    let future_temp = temp_path_in(&recovery_dir, &future_temp_record);
    fs::write(
        &future_temp,
        serde_json::to_vec(&future_temp_record).unwrap(),
    )
    .unwrap();

    let mismatch_temp_record = record(dead_owner_pid, 99, 9_000, "mismatch temp marker text");
    let mismatch_temp_owner = record(dead_owner_pid, 23, 9_000, "mismatch name owner");
    let mismatch_temp = temp_path_in(&recovery_dir, &mismatch_temp_owner);
    fs::write(
        &mismatch_temp,
        serde_json::to_vec(&mismatch_temp_record).unwrap(),
    )
    .unwrap();

    // 6. Unrelated files -> preserved.
    let unrelated = recovery_dir.join("notes.txt");
    fs::write(&unrelated, b"unrelated marker text").unwrap();
    let unrelated_temp = recovery_dir.join("other.json.tmp");
    fs::write(&unrelated_temp, b"unrelated temp marker").unwrap();

    let preserved = [
        &own_temp,
        &live_temp,
        &partial_temp,
        &empty_temp,
        &future_temp,
        &mismatch_temp,
        &unrelated,
        &unrelated_temp,
    ];
    let preserved_bytes: Vec<Vec<u8>> = preserved
        .iter()
        .map(|path| fs::read(path).unwrap())
        .collect();

    let report = cleanup_stale_temps_in(&recovery_dir, own_pid, process_alive);
    assert_eq!(
        report,
        TempCleanupReport {
            promoted: 2,
            removed: 1,
            failed: 0,
        }
    );

    // Promoted and cleaned paths.
    assert!(!promote_only_temp.exists());
    assert_eq!(read_record(&promote_only_final), Some(promote_only.clone()));
    assert!(!older_temp.exists());
    assert_eq!(read_record(&newer_final_path), Some(newer_final.clone()));
    assert!(!newer_temp.exists());
    assert_eq!(
        read_record(&stale_final_path),
        Some(newer_temp_record.clone())
    );

    // Preserved paths are still present and byte-identical.
    for (path, bytes) in preserved.iter().zip(&preserved_bytes) {
        assert!(path.is_file(), "{} must be preserved", path.display());
        assert_eq!(
            fs::read(path.as_path()).unwrap(),
            *bytes,
            "{} must be byte-identical",
            path.display()
        );
    }
    assert!(!own_temp_record.path_in(&recovery_dir).exists());
    assert!(!live_temp_record.path_in(&recovery_dir).exists());

    // The promoted dead-owner snapshot is now offered.
    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, process_alive),
        Some(newer_temp_record.clone())
    );

    // A second cleanup reports all zeros and changes nothing.
    let after_first = snapshot_files(&recovery_dir);
    let second = cleanup_stale_temps_in(&recovery_dir, own_pid, process_alive);
    assert_eq!(second, TempCleanupReport::default());
    assert_eq!(snapshot_files(&recovery_dir), after_first);
    assert_eq!(
        find_recoverable_for_process(&recovery_dir, own_pid, process_alive),
        Some(newer_temp_record.clone())
    );

    // A missing recovery directory reports zeros and is never created.
    let missing = dir.join("missing-recovery-dir");
    assert_eq!(cleanup_stale_temps(&missing), TempCleanupReport::default());
    assert_eq!(
        cleanup_stale_temps_in(&missing, own_pid, process_alive),
        TempCleanupReport::default()
    );
    assert!(
        !missing.exists(),
        "cleanup must never create a missing recovery directory"
    );

    // The public wrapper uses real process liveness.
    let wrapper_dir = dir.join("recovery-wrapper");
    let wrapper_record = record(dead_owner_pid, 50, 100, "wrapper dead temp marker text");
    let wrapper_temp = write_temp(&wrapper_dir, &wrapper_record);
    assert_eq!(
        cleanup_stale_temps(&wrapper_dir),
        TempCleanupReport {
            promoted: 1,
            removed: 0,
            failed: 0,
        }
    );
    assert!(!wrapper_temp.exists());
    assert_eq!(
        read_record(&wrapper_record.path_in(&wrapper_dir)),
        Some(wrapper_record.clone())
    );
    assert_eq!(
        find_recoverable(&wrapper_dir),
        Some(wrapper_record),
        "a promoted dead-owner temp must become recoverable"
    );
}

#[test]
fn isolated_addon_remove_and_update_simulation_keeps_recovery_and_settings() {
    // Filesystem-level simulation of RustyFiles Remove/Update at the
    // settings/recovery API level only; not a real RustyFiles UI test.
    let root = TempDir::new("addon-remove-update-sim");
    let config_dir = root.join("rustypad-config");
    let addons_root = root.join("addons");
    let addon_root = addons_root.join("rustypad");
    let version_010 = addon_root.join("0.1.0");
    let version_011 = addon_root.join("0.1.1");
    let installed_json = addon_root.join("installed.json");
    let fake_exe_marker = b"MZ fake rustypad.exe marker, isolated simulation only";

    fs::create_dir_all(&version_010).unwrap();
    fs::write(version_010.join("rustypad.exe"), fake_exe_marker).unwrap();
    fs::write(
        &installed_json,
        br#"{"addon":"rustypad","version":"0.1.0"}"#,
    )
    .unwrap();
    fs::create_dir_all(&config_dir).unwrap();

    let settings = Settings {
        word_wrap: false,
        ..Settings::default()
    };
    let settings_path = config_dir.join("settings.json");
    settings.save_to(&settings_path).unwrap();
    let settings_bytes = fs::read(&settings_path).unwrap();
    assert_eq!(Settings::load_from(&settings_path), settings);

    let resolved = rustypad::settings::recovery_dir_in(
        Some(&config_dir),
        Some(&root.join("local-app-data")),
        Some(&root.join("app-data")),
    )
    .expect("the isolated config override must resolve a recovery directory");
    assert_eq!(resolved, config_dir.join("recovery"));
    assert!(!resolved.starts_with(&addons_root));
    assert!(!resolved.starts_with(&addon_root));
    assert!(!resolved.starts_with(&version_010));
    assert!(!config_dir.starts_with(&addons_root));

    let own_pid = std::process::id();
    let mut owner = spawn_sleeper();
    let sibling = spawn_sleeper();
    let owner_marker = "recovered marker text from unsaved add-on session";
    let sibling_marker = "live sibling marker text stays protected";
    let owner_record = RecoveryRecord {
        version: RECOVERY_VERSION,
        pid: owner.pid(),
        stamp: 101,
        saved_at_ms: 1_000,
        original_path: Some(r"C:\Notes\unsaved-addon-draft.txt".to_string()),
        encoding: TextEncoding::Utf8,
        line_ending: LineEnding::Crlf,
        text: owner_marker.to_string(),
    };
    let sibling_record = record(sibling.pid(), 202, 9_000, sibling_marker);
    let owner_path = write_record(&resolved, &owner_record).unwrap();
    let sibling_path = write_record(&resolved, &sibling_record).unwrap();
    let owner_bytes = fs::read(&owner_path).unwrap();
    let sibling_bytes = fs::read(&sibling_path).unwrap();
    let recovery_before = snapshot_files(&resolved);
    assert!(owner_path.starts_with(&config_dir));
    assert!(!owner_path.starts_with(&addons_root));
    assert_eq!(
        find_recoverable(&resolved),
        None,
        "both live instances are still running, so nothing is offered yet"
    );

    // Simulate RustyFiles Remove: terminate the running owner and delete the
    // add-on folder recursively.
    owner.terminate();
    assert!(!process_alive(owner.pid()));
    assert_eq!(
        find_recoverable(&resolved),
        Some(owner_record.clone()),
        "the forced-ended owner snapshot becomes recoverable"
    );
    fs::remove_dir_all(&addon_root).unwrap();
    assert!(!addon_root.exists());
    assert!(!version_010.join("rustypad.exe").exists());

    assert!(
        resolved.is_dir(),
        "the recovery folder must survive add-on removal"
    );
    assert!(
        settings_path.is_file(),
        "settings must survive add-on removal"
    );
    assert_eq!(fs::read(&settings_path).unwrap(), settings_bytes);
    assert_eq!(fs::read(&owner_path).unwrap(), owner_bytes);
    assert_eq!(fs::read(&sibling_path).unwrap(), sibling_bytes);
    assert_eq!(snapshot_files(&resolved), recovery_before);
    assert_eq!(Settings::load_from(&settings_path), settings);
    let found =
        find_recoverable(&resolved).expect("dead owner snapshot must be offered after removal");
    assert_eq!(found, owner_record);
    assert_eq!(found.text, owner_marker);
    assert_eq!(
        find_recoverable_for_process(&resolved, own_pid, process_alive),
        Some(owner_record.clone())
    );
    assert!(process_alive(sibling.pid()), "the live sibling stays alive");
    assert_ne!(found.pid, sibling.pid());

    // Simulate Update: recreate 0.1.0, add 0.1.1, rewrite installed.json and
    // remove 0.1.0.
    fs::create_dir_all(&version_010).unwrap();
    fs::write(version_010.join("rustypad.exe"), fake_exe_marker).unwrap();
    fs::write(
        &installed_json,
        br#"{"addon":"rustypad","version":"0.1.0"}"#,
    )
    .unwrap();
    fs::create_dir_all(&version_011).unwrap();
    fs::write(
        version_011.join("rustypad.exe"),
        b"MZ fake rustypad.exe marker 0.1.1, isolated simulation only",
    )
    .unwrap();
    fs::write(
        &installed_json,
        br#"{"addon":"rustypad","version":"0.1.1"}"#,
    )
    .unwrap();
    fs::remove_dir_all(&version_010).unwrap();

    assert!(!version_010.exists());
    assert!(version_011.join("rustypad.exe").is_file());
    let installed_text = fs::read_to_string(&installed_json).unwrap();
    assert!(installed_text.contains("0.1.1"));
    assert!(
        resolved.is_dir(),
        "the recovery folder must survive an add-on update"
    );
    assert!(settings_path.is_file());
    assert_eq!(fs::read(&settings_path).unwrap(), settings_bytes);
    assert_eq!(fs::read(&owner_path).unwrap(), owner_bytes);
    assert_eq!(fs::read(&sibling_path).unwrap(), sibling_bytes);
    assert_eq!(snapshot_files(&resolved), recovery_before);
    assert_eq!(Settings::load_from(&settings_path), settings);
    assert_eq!(find_recoverable(&resolved), Some(owner_record.clone()));
    assert_eq!(
        find_recoverable_for_process(&resolved, own_pid, process_alive),
        Some(owner_record.clone())
    );
    assert!(process_alive(sibling.pid()));
    assert_eq!(
        rustypad::settings::recovery_dir_in(
            Some(&config_dir),
            Some(&root.join("local-app-data")),
            Some(&root.join("app-data")),
        ),
        Some(config_dir.join("recovery"))
    );
}

#[test]
fn sequential_handoffs_of_the_same_source_keep_both_restored_snapshots() {
    let dir = TempDir::new("handoff-race");
    let recovery_dir = dir.join("recovery");
    let live = spawn_sleeper();
    let dead_owner_pid = dead_pid();
    let source = record(dead_owner_pid, 1, 1_000, "source marker offered once");
    let source_path = write_record(&recovery_dir, &source).unwrap();
    let dead_sibling = record(dead_owner_pid, 2, 500, "dead sibling marker untouched");
    let dead_sibling_path = write_record(&recovery_dir, &dead_sibling).unwrap();
    let live_sibling = record(live.pid(), 2, 4_000, "live sibling marker untouched");
    let live_sibling_path = write_record(&recovery_dir, &live_sibling).unwrap();
    let dead_sibling_bytes = fs::read(&dead_sibling_path).unwrap();
    let live_sibling_bytes = fs::read(&live_sibling_path).unwrap();

    let own_pid = std::process::id();
    let first = RecoveryRecord {
        version: RECOVERY_VERSION,
        pid: own_pid,
        stamp: 101,
        saved_at_ms: 2_000,
        original_path: None,
        encoding: TextEncoding::Utf8,
        line_ending: LineEnding::Lf,
        text: source.text.clone(),
    };
    let second = RecoveryRecord {
        version: RECOVERY_VERSION,
        pid: own_pid,
        stamp: 102,
        saved_at_ms: 3_000,
        original_path: None,
        encoding: source.encoding,
        line_ending: source.line_ending,
        text: "second restored marker text".to_string(),
    };

    let first_handoff = handoff_restore(&recovery_dir, &source, &first).unwrap();
    assert!(first_handoff.source_removed);
    assert!(
        !first_handoff.source_cleanup_error,
        "a removed source is not a cleanup error"
    );
    assert!(!source_path.exists());

    let second_handoff = handoff_restore(&recovery_dir, &source, &second).unwrap();
    assert!(
        !second_handoff.source_removed,
        "the first handoff already removed the source"
    );
    assert!(
        !second_handoff.source_cleanup_error,
        "an already-removed source is a benign non-removal, not a cleanup error"
    );
    assert_ne!(first_handoff.new_path, second_handoff.new_path);
    assert_eq!(read_record(&first_handoff.new_path), Some(first.clone()));
    assert_eq!(read_record(&second_handoff.new_path), Some(second.clone()));
    assert_eq!(fs::read(&dead_sibling_path).unwrap(), dead_sibling_bytes);
    assert_eq!(fs::read(&live_sibling_path).unwrap(), live_sibling_bytes);
    assert!(
        fs::read_dir(&recovery_dir)
            .unwrap()
            .flatten()
            .all(|entry| !entry.file_name().to_string_lossy().ends_with(".tmp")),
        "no temporary file may remain"
    );
    assert_eq!(list_records(&recovery_dir).len(), 4);
    // A newly starting instance would still be offered only the dead sibling;
    // the two new records belong to this live process.
    assert_eq!(find_recoverable(&recovery_dir), Some(dead_sibling.clone()));
}
