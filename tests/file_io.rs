//! Integration tests for safe file reading and writing.

mod common;

use std::fs;
use std::io::Write;

use common::TempDir;
use rustypad::file_io::{
    ConflictKind, LineEnding, MAX_FILE_SIZE, ReadFileError, SaveError, SaveExpectation,
    TextEncoding, read_text_file, write_text_file,
};

#[test]
fn saves_and_reads_utf8_with_cyrillic_and_emoji() {
    let dir = TempDir::new("unicode");
    let path = dir.join("Привет мир.txt");
    let text = "Привет, rustypad! 😀\nВторая строка — ёлка, ёж и 👩‍💻.\n";

    let fingerprint = write_text_file(
        &path,
        text,
        LineEnding::Crlf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .expect("new file should save");
    assert_eq!(fingerprint.len, fs::metadata(&path).unwrap().len());

    let raw = fs::read(&path).unwrap();
    assert!(raw.starts_with("Привет".as_bytes()));
    assert!(raw.ends_with(b"\r\n"));
    assert!(!raw.starts_with(&[0xEF, 0xBB, 0xBF]));

    let loaded = read_text_file(&path).expect("saved file should load");
    assert_eq!(loaded.text, text);
    assert_eq!(loaded.encoding, TextEncoding::Utf8);
    assert_eq!(loaded.line_ending, LineEnding::Crlf);
    assert_eq!(loaded.fingerprint.sha256, fingerprint.sha256);
}

#[test]
fn empty_files_round_trip_as_utf8_text() {
    let dir = TempDir::new("empty");
    let path = dir.join("empty.txt");
    fs::write(&path, b"").unwrap();

    let loaded = read_text_file(&path).expect("empty file is valid text");
    assert_eq!(loaded.text, "");
    assert_eq!(loaded.encoding, TextEncoding::Utf8);
    assert_eq!(loaded.fingerprint.len, 0);

    write_text_file(
        &path,
        &loaded.text,
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"");
}

#[test]
fn lf_files_stay_lf_and_utf8_bom_is_preserved() {
    let dir = TempDir::new("bom-lf");
    let path = dir.join("unix-with-bom.txt");
    fs::write(&path, b"\xEF\xBB\xBFone\ntwo\n").unwrap();

    let loaded = read_text_file(&path).unwrap();
    assert_eq!(loaded.encoding, TextEncoding::Utf8Bom);
    assert_eq!(loaded.line_ending, LineEnding::Lf);
    assert_eq!(loaded.text, "one\ntwo\n");

    write_text_file(
        &path,
        "one\ntwo\nthree\n",
        LineEnding::Lf,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFone\ntwo\nthree\n");
}

#[test]
fn crlf_files_are_normalized_in_memory_and_restored_with_crlf() {
    let dir = TempDir::new("crlf");
    let path = dir.join("windows.txt");
    fs::write(&path, b"first\r\nsecond\r\n").unwrap();

    let loaded = read_text_file(&path).unwrap();
    assert_eq!(loaded.text, "first\nsecond\n");
    assert_eq!(loaded.line_ending, LineEnding::Crlf);

    write_text_file(
        &path,
        "first\nsecond\nthird\n",
        loaded.line_ending,
        loaded.encoding,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"first\r\nsecond\r\nthird\r\n");
}

#[test]
fn mixed_line_endings_follow_the_dominant_style() {
    let dir = TempDir::new("mixed");
    let path = dir.join("mixed.txt");
    fs::write(&path, b"a\r\nb\r\nc\nd").unwrap();

    let loaded = read_text_file(&path).unwrap();
    assert_eq!(loaded.line_ending, LineEnding::Crlf);
    assert_eq!(loaded.text, "a\nb\nc\nd");

    write_text_file(
        &path,
        &loaded.text,
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(
        fs::read(&path).unwrap(),
        b"a\nb\nc\nd",
        "explicit LF removes stray CR bytes"
    );
}

#[test]
fn paths_with_spaces_and_unicode_work_for_save_as() {
    let dir = TempDir::new("paths");
    let folder = dir.join("Мои документы 2026");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("заметка с пробелами и 😀.txt");

    write_text_file(
        &path,
        "содержимое\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();
    assert_eq!(loaded.text, "содержимое\n");
    assert!(path.is_file());
}

#[test]
fn a_missing_file_is_reported_as_not_found() {
    let dir = TempDir::new("missing");
    let path = dir.join("does-not-exist.txt");
    let error = read_text_file(&path).unwrap_err();
    assert_eq!(error, ReadFileError::NotFound(path));
    assert!(error.user_message().contains("could not be found"));
}

#[test]
fn a_directory_is_not_opened_as_a_document() {
    let dir = TempDir::new("directory");
    let error = read_text_file(dir.path()).unwrap_err();
    assert_eq!(error, ReadFileError::IsDirectory(dir.path().to_path_buf()));

    let destination = dir.join("sub");
    fs::create_dir_all(&destination).unwrap();
    let save_error = write_text_file(
        &destination,
        "x",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap_err();
    assert_eq!(save_error, SaveError::IsDirectory(destination));
}

#[test]
fn binary_files_are_refused_and_left_untouched() {
    let dir = TempDir::new("binary");
    let cases: &[(&str, &[u8], ReadFileError)] = &[
        (
            "nul.bin",
            b"hello\0world",
            ReadFileError::Binary(Default::default()),
        ),
        (
            "control.bin",
            b"hello\x01world",
            ReadFileError::Binary(Default::default()),
        ),
        (
            "utf16le.txt",
            b"\xFF\xFEH\0i\0",
            ReadFileError::UnsupportedEncoding {
                path: Default::default(),
                encoding: "UTF-16",
            },
        ),
        (
            "utf16be.txt",
            b"\xFE\xFF\0H\0i",
            ReadFileError::UnsupportedEncoding {
                path: Default::default(),
                encoding: "UTF-16",
            },
        ),
        (
            "utf32le.txt",
            b"\xFF\xFE\0\0H\0\0\0",
            ReadFileError::UnsupportedEncoding {
                path: Default::default(),
                encoding: "UTF-32",
            },
        ),
        (
            "cp1251.txt",
            b"\xCF\xF0\xE8\xE2\xE5\xF2",
            ReadFileError::InvalidUtf8(Default::default()),
        ),
    ];

    for (name, bytes, expected) in cases {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        let mut expected = expected.clone();
        match &mut expected {
            ReadFileError::Binary(p)
            | ReadFileError::UnsupportedEncoding { path: p, .. }
            | ReadFileError::InvalidUtf8(p) => *p = path.clone(),
            _ => {}
        }
        let error = read_text_file(&path).unwrap_err();
        assert_eq!(error, expected, "case {name}");
        assert_eq!(
            fs::read(&path).unwrap(),
            *bytes,
            "case {name} must not change the file"
        );
        assert!(!error.user_message().is_empty());
    }
}

#[test]
fn files_over_the_size_limit_are_refused_without_reading_them() {
    let dir = TempDir::new("large");
    let path = dir.join("large.txt");
    let file = fs::File::create(&path).unwrap();
    file.set_len(MAX_FILE_SIZE + 1).unwrap();
    drop(file);

    let error = read_text_file(&path).unwrap_err();
    match error {
        ReadFileError::TooLarge { size, .. } => assert_eq!(size, MAX_FILE_SIZE + 1),
        other => panic!("unexpected error: {other:?}"),
    }
    assert_eq!(fs::metadata(&path).unwrap().len(), MAX_FILE_SIZE + 1);
}

#[test]
fn save_stops_when_the_file_changed_in_another_program() {
    let dir = TempDir::new("external-change");
    let path = dir.join("shared.txt");
    write_text_file(
        &path,
        "original\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();

    fs::write(&path, "edited elsewhere!\n").unwrap();
    let error = write_text_file(
        &path,
        "my unsaved edit\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::ModifiedExternally));
    assert_eq!(fs::read_to_string(&path).unwrap(), "edited elsewhere!\n");
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        1,
        "no temp files are left behind"
    );

    // An explicit overwrite is allowed once the user confirms it.
    write_text_file(
        &path,
        "my unsaved edit\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "my unsaved edit\n");
}

#[test]
fn changing_only_the_modification_time_still_counts_as_external_change() {
    let dir = TempDir::new("touched");
    let path = dir.join("touched.txt");
    write_text_file(
        &path,
        "same\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();

    // Rewriting the same bytes gives a new modification time on NTFS.
    std::thread::sleep(std::time::Duration::from_millis(20));
    fs::write(&path, "same\n").unwrap();

    let error = write_text_file(
        &path,
        "new\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::ModifiedExternally));
    assert_eq!(fs::read_to_string(&path).unwrap(), "same\n");
}

#[test]
fn save_stops_when_the_file_was_deleted_externally() {
    let dir = TempDir::new("deleted");
    let path = dir.join("gone.txt");
    write_text_file(
        &path,
        "hello\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();
    fs::remove_file(&path).unwrap();

    let error = write_text_file(
        &path,
        "still here\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::DeletedExternally));
    assert!(
        !path.exists(),
        "a deleted file is not silently recreated by a regular Save"
    );

    write_text_file(
        &path,
        "still here\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "still here\n");
}

#[test]
fn creating_a_new_file_does_not_overwrite_a_file_that_appeared() {
    let dir = TempDir::new("appeared");
    let path = dir.join("new.txt");
    fs::write(&path, "already here").unwrap();

    let error = write_text_file(
        &path,
        "new content",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap_err();
    assert_eq!(error, SaveError::Conflict(ConflictKind::Appeared));
    assert_eq!(fs::read_to_string(&path).unwrap(), "already here");
}

#[test]
#[allow(
    clippy::permissions_set_readonly_false,
    reason = "clears the read-only attribute so the temporary directory can be removed"
)]
fn read_only_files_are_not_overwritten() {
    let dir = TempDir::new("readonly");
    let path = dir.join("locked.txt");
    write_text_file(
        &path,
        "keep me\n",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap();
    let loaded = read_text_file(&path).unwrap();

    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();

    for expectation in [
        SaveExpectation::Match(&loaded.fingerprint),
        SaveExpectation::ConfirmedOverwrite,
    ] {
        let error = write_text_file(
            &path,
            "overwrite\n",
            LineEnding::Lf,
            TextEncoding::Utf8,
            expectation,
        )
        .unwrap_err();
        assert_eq!(error, SaveError::ReadOnly(path.clone()));
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), "keep me\n");
    assert_eq!(
        fs::read_dir(dir.path()).unwrap().count(),
        1,
        "no temp files are left behind"
    );

    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(false);
    fs::set_permissions(&path, permissions).unwrap();
}

#[test]
fn saving_into_a_missing_folder_reports_the_parent_folder() {
    let dir = TempDir::new("no-parent");
    let path = dir.join("missing-folder").join("note.txt");
    let error = write_text_file(
        &path,
        "text",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Absent,
    )
    .unwrap_err();
    assert_eq!(error, SaveError::ParentMissing(path));
}

#[test]
fn a_file_locked_by_another_process_is_reported_as_access_denied() {
    let dir = TempDir::new("exclusive");
    let path = dir.join("in-use.txt");
    fs::write(&path, "busy").unwrap();

    let mut options = fs::OpenOptions::new();
    options.read(true).write(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(0);
    }
    let mut lock = options.open(&path).unwrap();
    lock.write_all(b"").unwrap();

    let read_error = read_text_file(&path).unwrap_err();
    #[cfg(windows)]
    assert_eq!(read_error, ReadFileError::PermissionDenied(path.clone()));

    let save_error = write_text_file(
        &path,
        "changed",
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::ConfirmedOverwrite,
    )
    .unwrap_err();
    #[cfg(windows)]
    assert_eq!(save_error, SaveError::PermissionDenied(path.clone()));

    drop(lock);
    assert_eq!(fs::read_to_string(&path).unwrap(), "busy");
}

#[test]
fn saved_text_always_uses_the_requested_line_endings_and_bom() {
    let dir = TempDir::new("encode");
    let path = dir.join("encoded.txt");
    write_text_file(
        &path,
        "a\r\nb\rc\n",
        LineEnding::Crlf,
        TextEncoding::Utf8Bom,
        SaveExpectation::Absent,
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"\xEF\xBB\xBFa\r\nb\r\nc\r\n");

    let loaded = read_text_file(&path).unwrap();
    write_text_file(
        &path,
        &loaded.text,
        LineEnding::Lf,
        TextEncoding::Utf8,
        SaveExpectation::Match(&loaded.fingerprint),
    )
    .unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"a\nb\nc\n");
}
