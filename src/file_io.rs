//! Safe text-file input and output.
//!
//! Reading is conservative: files are opened only when they are valid UTF-8
//! plain text within [`MAX_FILE_SIZE`]. Unknown encodings and binary content
//! are refused with a specific error instead of being guessed or converted.
//!
//! Saving is atomic: bytes go to a temporary file in the destination folder,
//! are flushed to disk, and only then replace the target. Existing files are
//! checked against the fingerprint recorded at load or save time so an edit
//! made in another program is never overwritten silently.
//!
//! Symbolic links (and directory junctions) are resolved so the link itself
//! is never replaced: the resolved target is updated instead. On Windows an
//! existing target is replaced with `ReplaceFileW`, which preserves its DACL,
//! alternate data streams, hidden/system attributes and creation time; a new
//! target still uses a sibling temporary file and rename.

use std::borrow::Cow;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[cfg(windows)]
use std::os::windows::ffi::OsStrExt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Largest file rustypad will load (16 MiB).
///
/// This keeps memory use predictable. A streaming editor for larger files is a
/// separate future feature; until then oversized files are refused untouched.
pub const MAX_FILE_SIZE: u64 = 16 * 1024 * 1024;

/// Human-readable limit used in messages.
pub const MAX_FILE_SIZE_LABEL: &str = "16 MB";

/// Line-ending convention used when writing a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LineEnding {
    /// Unix line endings (`\n`).
    Lf,
    /// Windows line endings (`\r\n`).
    Crlf,
}

impl LineEnding {
    /// The default for new documents on Windows.
    pub const DEFAULT: Self = Self::Crlf;

    /// Short label shown in the status bar.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Lf => "LF",
            Self::Crlf => "CRLF",
        }
    }

    /// Longer description used in messages.
    pub const fn description(self) -> &'static str {
        match self {
            Self::Lf => "LF (Unix)",
            Self::Crlf => "CRLF (Windows)",
        }
    }
}

/// Text encoding rustypad can read and write without conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextEncoding {
    /// UTF-8 without a byte-order mark.
    Utf8,
    /// UTF-8 with a leading byte-order mark.
    Utf8Bom,
}

impl TextEncoding {
    /// Short label shown in the status bar.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Utf8 => "UTF-8",
            Self::Utf8Bom => "UTF-8 BOM",
        }
    }
}

/// Fingerprint of the file on disk at the moment it was loaded or saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiskFingerprint {
    /// File length in bytes.
    pub len: u64,
    /// Last modification time reported by the file system, when available.
    pub modified: Option<SystemTime>,
    /// SHA-256 of the raw file bytes.
    pub sha256: [u8; 32],
    /// Final path of the file after resolving symbolic links at load or save
    /// time, when it could be resolved. Used to detect a link retargeted to a
    /// different file between opening and saving.
    pub resolved_target: Option<PathBuf>,
}

/// Content read from a text file, normalized for editing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedFile {
    /// Text with all line endings normalized to `\n`.
    pub text: String,
    /// Encoding detected in the file.
    pub encoding: TextEncoding,
    /// Dominant line ending detected in the file.
    pub line_ending: LineEnding,
    /// State of the file on disk when it was read.
    pub fingerprint: DiskFingerprint,
}

/// Why a file could not be opened as a text document.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum ReadFileError {
    /// The path does not exist.
    #[error("file not found")]
    NotFound(PathBuf),
    /// The operating system denied access.
    #[error("permission denied")]
    PermissionDenied(PathBuf),
    /// The path is a directory.
    #[error("path is a directory")]
    IsDirectory(PathBuf),
    /// The file is larger than [`MAX_FILE_SIZE`].
    #[error("file is too large")]
    TooLarge {
        /// Path that was refused.
        path: PathBuf,
        /// Size reported by the file system, or the number of bytes read.
        size: u64,
    },
    /// The file contains NUL or control bytes and looks binary.
    #[error("file appears to be binary")]
    Binary(PathBuf),
    /// The file uses UTF-16 or UTF-32, which are not supported yet.
    #[error("unsupported encoding: {encoding}")]
    UnsupportedEncoding {
        /// Path that was refused.
        path: PathBuf,
        /// Encoding family detected from the byte-order mark.
        encoding: &'static str,
    },
    /// The bytes are not valid UTF-8.
    #[error("file is not valid UTF-8")]
    InvalidUtf8(PathBuf),
    /// Any other operating-system error.
    #[error("i/o error: {message}")]
    Io {
        /// Path that failed.
        path: PathBuf,
        /// Operating-system error text.
        message: String,
    },
}

impl ReadFileError {
    /// Clear, user-facing explanation shown in the error dialog.
    pub fn user_message(&self) -> String {
        match self {
            Self::NotFound(path) => format!(
                "The file could not be found.\n\n{}\n\nIt may have been moved, renamed, or deleted.",
                path.display()
            ),
            Self::PermissionDenied(path) => format!(
                "rustypad does not have permission to open this file.\n\n{}\n\nCheck the file's permissions or choose another file.",
                path.display()
            ),
            Self::IsDirectory(path) => {
                format!(
                    "This path is a folder, not a text file.\n\n{}",
                    path.display()
                )
            }
            Self::TooLarge { path, size } => format!(
                "This file is too large to open safely.\n\n{}\n\nIts size is {size} bytes; the current limit is {MAX_FILE_SIZE_LABEL}. The file was not loaded and was left untouched.",
                path.display()
            ),
            Self::Binary(path) => format!(
                "This looks like a binary file, so rustypad did not open it.\n\n{}\n\nrustypad edits plain text only and will not risk damaging binary data.",
                path.display()
            ),
            Self::UnsupportedEncoding { path, encoding } => format!(
                "This file uses {encoding}, which rustypad does not support yet.\n\n{}\n\nThe file was not opened or converted. Save it as UTF-8 in another application and try again.",
                path.display()
            ),
            Self::InvalidUtf8(path) => format!(
                "This file is not valid UTF-8 and may use another encoding.\n\n{}\n\nrustypad did not open or convert it, so the original file is untouched.",
                path.display()
            ),
            Self::Io { path, message } => {
                format!(
                    "The file could not be read.\n\n{}\n\n{message}",
                    path.display()
                )
            }
        }
    }
}

/// What rustypad expects to find at the destination before replacing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveExpectation<'a> {
    /// The destination must not exist yet.
    Absent,
    /// The user confirmed replacement in the system Save As dialog.
    ConfirmedOverwrite,
    /// The destination must still match the state recorded at load/save time.
    Match(&'a DiskFingerprint),
}

/// How the file on disk differs from the recorded fingerprint.
#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum ConflictKind {
    /// The file exists but its content or timestamp changed.
    #[error("file changed on disk")]
    ModifiedExternally,
    /// The file was deleted or moved after it was opened.
    #[error("file was deleted on disk")]
    DeletedExternally,
    /// A file appeared where a new file was about to be created.
    #[error("a file already exists at this path")]
    Appeared,
    /// A symbolic link now points to a different file than when it was opened.
    #[error("symbolic link target changed")]
    Retargeted,
}

/// Why a save did not complete.
///
/// Ordinary errors leave the previous destination untouched. The explicit
/// Windows `Replace*` errors keep the new text in `temp`; with no backup name
/// `ReplaceMoveFailed` (1176) can leave the original missing or unchanged, and
/// `ReplaceIncomplete` (1177) leaves the original renamed somewhere in the
/// same folder.
#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum SaveError {
    /// The destination changed since it was loaded or saved.
    #[error("{0}")]
    Conflict(ConflictKind),
    /// The destination is a directory.
    #[error("path is a directory")]
    IsDirectory(PathBuf),
    /// The destination is read-only.
    #[error("file is read-only")]
    ReadOnly(PathBuf),
    /// The operating system denied access.
    #[error("permission denied")]
    PermissionDenied(PathBuf),
    /// The destination folder does not exist.
    #[error("destination folder does not exist")]
    ParentMissing(PathBuf),
    /// A symbolic link chain is too long or loops back on itself.
    #[error("symbolic link loop")]
    SymlinkLoop(PathBuf),
    /// Windows could not remove the old file while replacing it (error 1175).
    /// Both files retain their original names; the new content is kept in
    /// `temp`.
    #[error("could not remove the file being replaced")]
    ReplaceRemoveFailed {
        /// User-visible destination path.
        path: PathBuf,
        /// Temporary file holding the new content.
        temp: PathBuf,
    },
    /// Windows could not move the replacement file into place (error 1176).
    /// With no backup name the replaced file may be gone or still present;
    /// the new content is kept in `temp`.
    #[error("could not move the replacement file into place")]
    ReplaceMoveFailed {
        /// User-visible destination path.
        path: PathBuf,
        /// Temporary file holding the new content.
        temp: PathBuf,
    },
    /// Windows could not complete the replacement after renaming the old file
    /// (error 1177). The old file remains under an unknown name in the same
    /// folder; the replacement content is kept in `temp`.
    #[error("could not complete the file replacement")]
    ReplaceIncomplete {
        /// User-visible destination path.
        path: PathBuf,
        /// Temporary file holding the new content.
        temp: PathBuf,
    },
    /// Any other operating-system error.
    #[error("i/o error: {message}")]
    Io {
        /// Path that failed.
        path: PathBuf,
        /// Operating-system error text.
        message: String,
    },
}

impl SaveError {
    /// Title for the conflict dialog, or `None` for a plain save error.
    pub fn conflict_kind(&self) -> Option<ConflictKind> {
        match self {
            Self::Conflict(kind) => Some(*kind),
            _ => None,
        }
    }

    /// Clear, user-facing explanation shown in a dialog.
    pub fn user_message(&self) -> String {
        match self {
            Self::Conflict(ConflictKind::ModifiedExternally) => {
                "The file changed on disk since you opened or last saved it.\n\nrustypad stopped before overwriting it. Choose Overwrite anyway to replace the newer version, Reload from disk to discard your edits in this window, or Cancel.".to_string()
            }
            Self::Conflict(ConflictKind::DeletedExternally) => {
                "The file was moved or deleted outside rustypad.\n\nChoose Overwrite anyway to save it again at this location, or Cancel.".to_string()
            }
            Self::Conflict(ConflictKind::Appeared) => {
                "A file already exists at this location.\n\nrustypad did not overwrite it. Choose Overwrite anyway to replace it, or Cancel.".to_string()
            }
            Self::Conflict(ConflictKind::Retargeted) => {
                "The symbolic link now points to a different file than when this document was opened or last saved.\n\nrustypad did not write to the new target. Reload from Disk loads the current link target and discards your edits in this window; Cancel keeps your document open so you can use Save As to save it to another file.".to_string()
            }
            Self::IsDirectory(path) => {
                format!("This path is a folder, not a file.\n\n{}", path.display())
            }
            Self::ReadOnly(path) => format!(
                "This file is read-only.\n\n{}\n\nrustypad did not modify it. Clear the Read-only attribute in File Explorer or use Save As to write a new file.",
                path.display()
            ),
            Self::PermissionDenied(path) => format!(
                "rustypad does not have permission to save this file.\n\n{}\n\nThe file may be open in another application, or the folder may not allow writing. The original file was left untouched.",
                path.display()
            ),
            Self::ParentMissing(path) => format!(
                "The folder for this file does not exist.\n\n{}\n\nCreate the folder first or choose another location.",
                path.display()
            ),
            Self::SymlinkLoop(path) => format!(
                "This path is a symbolic link that points to itself or forms a loop.\n\n{}\n\nrustypad left the link and its targets untouched. Fix or remove the link in File Explorer and try again.",
                path.display()
            ),
            Self::ReplaceRemoveFailed { path, temp } => format!(
                "Windows could not remove the old file while replacing it (error 1175).\n\n{}\n\nWindows kept the target and replacement file names. Your new text was kept in this temporary file:\n{}\n\nThe original file was not changed. Check the folder and its permissions, then try saving again or use Save As to save to another location.",
                path.display(),
                display_path(temp)
            ),
            Self::ReplaceMoveFailed { path, temp } => format!(
                "Windows could not move the replacement file into place (error 1176).\n\n{}\n\nYour new text was kept in this temporary file:\n{}\n\nBecause no backup file was requested, the original file at the path above may be missing or may still contain the old text. Check the folder before trying again, or use Save As to save your text to another file.",
                path.display(),
                display_path(temp)
            ),
            Self::ReplaceIncomplete { path, temp } => format!(
                "Windows could not complete the file replacement (error 1177).\n\n{}\n\nYour new text was kept in this temporary file:\n{}\n\nWindows also renamed the original file somewhere in the same folder (its new name is not known). Check the folder before trying again or use Save As to save your text to another file.",
                path.display(),
                display_path(temp)
            ),
            Self::Io { path, message } => {
                format!("The file could not be saved.\n\n{}\n\n{message}", path.display())
            }
        }
    }

    /// Whether a failure leaves the temporary file as the only kept copy of
    /// the new text, so the caller must not delete it.
    fn keeps_temporary_file(&self) -> bool {
        matches!(
            self,
            Self::ReplaceRemoveFailed { .. }
                | Self::ReplaceMoveFailed { .. }
                | Self::ReplaceIncomplete { .. }
        )
    }
}

/// Reads a UTF-8 text file, refusing binary data, unsupported encodings, and
/// files larger than [`MAX_FILE_SIZE`].
///
/// Returned text has `\r\n` and lone `\r` normalized to `\n`. The detected
/// dominant line ending and optional UTF-8 BOM are kept so saving can restore
/// the original conventions.
pub fn read_text_file(path: &Path) -> Result<LoadedFile, ReadFileError> {
    let metadata = fs::metadata(path).map_err(|error| map_read_io(path, error))?;
    if metadata.is_dir() {
        return Err(ReadFileError::IsDirectory(path.to_path_buf()));
    }
    if metadata.len() > MAX_FILE_SIZE {
        return Err(ReadFileError::TooLarge {
            path: path.to_path_buf(),
            size: metadata.len(),
        });
    }

    let file = File::open(path).map_err(|error| map_read_io(path, error))?;
    let file_metadata = file.metadata().map_err(|error| map_read_io(path, error))?;
    if file_metadata.len() > MAX_FILE_SIZE {
        return Err(ReadFileError::TooLarge {
            path: path.to_path_buf(),
            size: file_metadata.len(),
        });
    }

    let mut raw = Vec::with_capacity(usize::try_from(file_metadata.len()).unwrap_or(0));
    file.take(MAX_FILE_SIZE + 1)
        .read_to_end(&mut raw)
        .map_err(|error| map_read_io(path, error))?;
    if raw.len() as u64 > MAX_FILE_SIZE {
        return Err(ReadFileError::TooLarge {
            path: path.to_path_buf(),
            size: raw.len() as u64,
        });
    }

    let (encoding, payload) = detect_encoding(path, &raw)?;
    let text =
        std::str::from_utf8(payload).map_err(|_| ReadFileError::InvalidUtf8(path.to_path_buf()))?;
    if text
        .chars()
        .any(|c| c.is_control() && !matches!(c, '\t' | '\n' | '\r' | '\x0C'))
    {
        return Err(ReadFileError::Binary(path.to_path_buf()));
    }

    let line_ending = detect_line_ending(text);
    let normalized = normalize_newlines(text).into_owned();
    let resolved_target = resolve_target(path)
        .ok()
        .filter(|resolved| resolved.exists)
        .map(|resolved| resolved.path)
        .or_else(|| fs::canonicalize(path).ok());
    let fingerprint = DiskFingerprint {
        len: raw.len() as u64,
        modified: file_metadata.modified().ok(),
        sha256: sha256_bytes(&raw),
        resolved_target,
    };

    Ok(LoadedFile {
        text: normalized,
        encoding,
        line_ending,
        fingerprint,
    })
}

/// Writes UTF-8 text safely, replacing `path` only after the new content is on
/// disk and the destination still satisfies `expectation`.
///
/// Symbolic links and junctions are followed: the resolved target is updated
/// and the link itself is left untouched. Text is normalized to `\n`
/// internally, then written with `line_ending` and `encoding`. Existing files
/// on Windows are replaced with `ReplaceFileW` (preserving DACL, alternate
/// data streams, hidden attributes and creation time); new files use a
/// sibling temporary file and rename. On failure the temporary file is
/// removed and the previous destination is left untouched, except for the
/// explicit `Replace*` errors that keep it as the only copy of the new text.
pub fn write_text_file(
    path: &Path,
    text: &str,
    line_ending: LineEnding,
    encoding: TextEncoding,
    expectation: SaveExpectation<'_>,
) -> Result<DiskFingerprint, SaveError> {
    let bytes = encode_text(text, line_ending, encoding);
    // Check before creating the temporary file so conflicts are reported even
    // when the folder is healthy, and again just before the atomic replace.
    let first = verify_expectation(path, expectation)?;
    ensure_writable_destination(path, &first)?;

    let temp_parent = parent_folder(&first.path).to_path_buf();
    let (temp_path, mut temp_file) = create_temp_file(path, &first.path, &temp_parent)?;

    let result = (|| -> Result<DiskFingerprint, SaveError> {
        temp_file
            .write_all(&bytes)
            .and_then(|()| temp_file.sync_all())
            .map_err(|error| SaveError::Io {
                path: path.to_path_buf(),
                message: error.to_string(),
            })?;
        drop(temp_file);

        // Narrow the race window: confirm once more that nobody changed the
        // destination (or retargeted a symbolic link) while the new bytes were
        // being written.
        let second = verify_expectation(path, expectation)?;
        if !same_resolved_path(&first.path, &second.path) {
            return Err(SaveError::Conflict(ConflictKind::Retargeted));
        }
        ensure_writable_destination(path, &second)?;

        if second.exists {
            replace_existing_file(&second.path, &temp_path, path)?;
        } else {
            fs::rename(&temp_path, &second.path).map_err(|error| map_save_io(path, error))?;
        }

        let modified = fs::metadata(&second.path)
            .ok()
            .and_then(|meta| meta.modified().ok());
        Ok(DiskFingerprint {
            len: bytes.len() as u64,
            modified,
            sha256: sha256_bytes(&bytes),
            resolved_target: Some(second.path),
        })
    })();

    if let Err(error) = &result
        && !error.keeps_temporary_file()
    {
        let _ = fs::remove_file(&temp_path);
    }
    result
}

/// Converts line endings to `\n` without touching other characters.
///
/// Borrows the input unchanged when it contains no `\r`, so the common case
/// costs no allocation.
pub fn normalize_newlines(text: &str) -> Cow<'_, str> {
    if !text.contains('\r') {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

/// Encodes normalized text with the requested line endings and optional BOM.
pub fn encode_text(text: &str, line_ending: LineEnding, encoding: TextEncoding) -> Vec<u8> {
    let normalized = normalize_newlines(text);
    let capacity = normalized.len()
        + match line_ending {
            LineEnding::Crlf => normalized.bytes().filter(|&b| b == b'\n').count(),
            LineEnding::Lf => 0,
        }
        + usize::from(encoding == TextEncoding::Utf8Bom) * 3;
    let mut out = Vec::with_capacity(capacity);

    if encoding == TextEncoding::Utf8Bom {
        out.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    }
    match line_ending {
        LineEnding::Lf => out.extend_from_slice(normalized.as_bytes()),
        LineEnding::Crlf => {
            for (index, segment) in normalized.split('\n').enumerate() {
                if index > 0 {
                    out.extend_from_slice(b"\r\n");
                }
                out.extend_from_slice(segment.as_bytes());
            }
        }
    }
    out
}

/// Detects whether CRLF or LF dominates a text.
pub fn detect_line_ending(text: &str) -> LineEnding {
    let bytes = text.as_bytes();
    let (mut crlf, mut lf) = (0usize, 0usize);
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'\r' if bytes.get(index + 1) == Some(&b'\n') => {
                crlf += 1;
                index += 2;
            }
            b'\n' => {
                lf += 1;
                index += 1;
            }
            _ => index += 1,
        }
    }
    if crlf > 0 && crlf >= lf {
        LineEnding::Crlf
    } else if lf > 0 {
        LineEnding::Lf
    } else {
        LineEnding::DEFAULT
    }
}

fn detect_encoding<'a>(
    path: &Path,
    raw: &'a [u8],
) -> Result<(TextEncoding, &'a [u8]), ReadFileError> {
    if raw.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) || raw.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
        return Err(ReadFileError::UnsupportedEncoding {
            path: path.to_path_buf(),
            encoding: "UTF-32",
        });
    }
    if raw.starts_with(&[0xFF, 0xFE]) || raw.starts_with(&[0xFE, 0xFF]) {
        return Err(ReadFileError::UnsupportedEncoding {
            path: path.to_path_buf(),
            encoding: "UTF-16",
        });
    }
    if raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Ok((TextEncoding::Utf8Bom, &raw[3..]));
    }
    if raw.contains(&0) {
        return Err(ReadFileError::Binary(path.to_path_buf()));
    }
    Ok((TextEncoding::Utf8, raw))
}

fn parent_folder(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

const MAX_SYMLINK_HOPS: usize = 64;

/// Final destination of a logical path after following symbolic links and
/// directory junctions, including a dangling final link.
#[derive(Debug)]
struct ResolvedTarget {
    /// Resolved path (not a symbolic link).
    path: PathBuf,
    /// Whether a file system entry exists at `path`.
    exists: bool,
}

#[derive(Debug)]
enum ResolveError {
    ParentMissing,
    AccessDenied,
    Loop,
    Io(io::Error),
}

fn is_symlink_loop_error(error: &io::Error) -> bool {
    #[cfg(windows)]
    {
        // ERROR_CANT_RESOLVE_FILENAME (1921): the path has a symbolic link
        // loop or exceeds the maximum reparse-point depth.
        error.raw_os_error() == Some(1921)
    }
    #[cfg(not(windows))]
    {
        // ELOOP differs between Unix-like systems.
        let eloop = if cfg!(target_os = "macos") { 62 } else { 40 };
        error.raw_os_error() == Some(eloop)
    }
}

/// Formats a path for user-facing messages without the `\\?\` verbatim
/// prefix that `canonicalize` adds on Windows.
fn display_path(path: &Path) -> String {
    let text = path.display().to_string();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{rest}");
    }
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        return rest.to_string();
    }
    text
}

/// Resolves the parent folder with `canonicalize` (which follows intermediate
/// symlinks/junctions) and then follows a leaf symbolic link chain. A dangling
/// final link resolves to the missing target path (`exists: false`), so saving
/// through it can create the target instead of replacing the link.
fn resolve_target(logical: &Path) -> Result<ResolvedTarget, ResolveError> {
    let mut current = std::path::absolute(logical).map_err(ResolveError::Io)?;
    for _ in 0..=MAX_SYMLINK_HOPS {
        let (Some(parent), Some(name)) = (current.parent(), current.file_name()) else {
            let exists = fs::symlink_metadata(&current).is_ok();
            return Ok(ResolvedTarget {
                path: current,
                exists,
            });
        };
        let canonical_parent = match fs::canonicalize(parent) {
            Ok(path) => path,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(ResolveError::ParentMissing);
            }
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                return Err(ResolveError::AccessDenied);
            }
            Err(error) if is_symlink_loop_error(&error) => return Err(ResolveError::Loop),
            Err(error) => return Err(ResolveError::Io(error)),
        };
        let candidate = canonical_parent.join(name);
        match fs::symlink_metadata(&candidate) {
            Ok(meta) if meta.file_type().is_symlink() => {
                let link = match fs::read_link(&candidate) {
                    Ok(link) => link,
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {
                        return Ok(ResolvedTarget {
                            path: candidate,
                            exists: false,
                        });
                    }
                    Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                        return Err(ResolveError::AccessDenied);
                    }
                    Err(error) if is_symlink_loop_error(&error) => {
                        return Err(ResolveError::Loop);
                    }
                    Err(error) => return Err(ResolveError::Io(error)),
                };
                current = if link.is_absolute() {
                    link
                } else {
                    canonical_parent.join(link)
                };
            }
            Ok(_) => {
                return Ok(ResolvedTarget {
                    path: candidate,
                    exists: true,
                });
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(ResolvedTarget {
                    path: candidate,
                    exists: false,
                });
            }
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                return Err(ResolveError::AccessDenied);
            }
            Err(error) if is_symlink_loop_error(&error) => return Err(ResolveError::Loop),
            Err(error) => return Err(ResolveError::Io(error)),
        }
    }
    Err(ResolveError::Loop)
}

fn map_resolve_error(logical: &Path, error: ResolveError) -> SaveError {
    match error {
        ResolveError::ParentMissing => SaveError::ParentMissing(logical.to_path_buf()),
        ResolveError::AccessDenied => SaveError::PermissionDenied(logical.to_path_buf()),
        ResolveError::Loop => SaveError::SymlinkLoop(logical.to_path_buf()),
        ResolveError::Io(error) => map_save_io(logical, error),
    }
}

fn same_resolved_path(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    // For existing paths compare canonical final paths exactly: `canonicalize`
    // returns the on-disk name (correct case, long name instead of an 8.3
    // alias), so distinct files in case-sensitive Windows folders stay
    // distinct. If only one path exists, they are different destinations.
    match (fs::canonicalize(left), fs::canonicalize(right)) {
        (Ok(left), Ok(right)) => return left == right,
        (Err(_), Err(_)) => {}
        _ => return false,
    }
    #[cfg(windows)]
    {
        left.as_os_str()
            .to_string_lossy()
            .eq_ignore_ascii_case(&right.as_os_str().to_string_lossy())
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Returns whether `a` and `b` refer to the same file after resolving
/// symbolic links (case-insensitive on Windows).
pub fn same_file_path(a: &Path, b: &Path) -> bool {
    match (resolve_target(a), resolve_target(b)) {
        (Ok(left), Ok(right)) => same_resolved_path(&left.path, &right.path),
        _ => {
            let left = std::path::absolute(a).unwrap_or_else(|_| a.to_path_buf());
            let right = std::path::absolute(b).unwrap_or_else(|_| b.to_path_buf());
            same_resolved_path(&left, &right)
        }
    }
}

/// Checks `expectation` against the resolved destination target and returns
/// the target that was checked.
fn verify_expectation(
    logical: &Path,
    expectation: SaveExpectation<'_>,
) -> Result<ResolvedTarget, SaveError> {
    let resolved = resolve_target(logical).map_err(|error| map_resolve_error(logical, error))?;
    let meta = if resolved.exists {
        match fs::metadata(&resolved.path) {
            Ok(meta) => Some(meta),
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(error) => return Err(map_save_io(logical, error)),
        }
    } else {
        None
    };
    let exists = meta.is_some();
    match expectation {
        SaveExpectation::Absent => match meta {
            Some(meta) if meta.is_dir() => Err(SaveError::IsDirectory(logical.to_path_buf())),
            Some(_) => Err(SaveError::Conflict(ConflictKind::Appeared)),
            None => Ok(ResolvedTarget {
                path: resolved.path,
                exists,
            }),
        },
        SaveExpectation::ConfirmedOverwrite => {
            if let Some(meta) = &meta
                && meta.is_dir()
            {
                return Err(SaveError::IsDirectory(logical.to_path_buf()));
            }
            Ok(ResolvedTarget {
                path: resolved.path,
                exists,
            })
        }
        SaveExpectation::Match(saved) => {
            let Some(meta) = meta else {
                return Err(SaveError::Conflict(ConflictKind::DeletedExternally));
            };
            if meta.is_dir() {
                return Err(SaveError::IsDirectory(logical.to_path_buf()));
            }
            if let Some(expected_target) = &saved.resolved_target
                && !same_resolved_path(&resolved.path, expected_target)
            {
                return Err(SaveError::Conflict(ConflictKind::Retargeted));
            }
            let unchanged_meta = meta.len() == saved.len && meta.modified().ok() == saved.modified;
            if !unchanged_meta {
                return Err(SaveError::Conflict(ConflictKind::ModifiedExternally));
            }
            match hash_existing_file(logical, &resolved.path) {
                Ok(hash) if hash == saved.sha256 => Ok(ResolvedTarget {
                    path: resolved.path,
                    exists,
                }),
                Ok(_) => Err(SaveError::Conflict(ConflictKind::ModifiedExternally)),
                Err(error) => Err(error),
            }
        }
    }
}

fn ensure_writable_destination(logical: &Path, resolved: &ResolvedTarget) -> Result<(), SaveError> {
    if !resolved.exists {
        return Ok(());
    }
    match fs::metadata(&resolved.path) {
        Ok(meta) if meta.is_dir() => Err(SaveError::IsDirectory(logical.to_path_buf())),
        Ok(meta) if meta.permissions().readonly() => {
            Err(SaveError::ReadOnly(logical.to_path_buf()))
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(map_save_io(logical, error)),
    }
}

fn hash_existing_file(logical: &Path, target: &Path) -> Result<[u8; 32], SaveError> {
    let mut file = File::open(target).map_err(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            SaveError::Conflict(ConflictKind::DeletedExternally)
        } else {
            map_save_io(logical, error)
        }
    })?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|error| SaveError::Io {
            path: logical.to_path_buf(),
            message: error.to_string(),
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().into())
}

fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn create_temp_file(
    logical: &Path,
    target: &Path,
    parent: &Path,
) -> Result<(PathBuf, File), SaveError> {
    let stem = target
        .file_name()
        .map_or_else(|| OsString::from("document"), OsString::from);
    for attempt in 0..100u32 {
        let mut name = OsString::from(".");
        name.push(&stem);
        name.push(format!(".rustypad-{}-{attempt}.tmp", std::process::id()));
        let temp_path = parent.join(name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp_path)
        {
            Ok(file) => return Ok((temp_path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(map_save_io(logical, error)),
        }
    }
    Err(SaveError::Io {
        path: logical.to_path_buf(),
        message: "could not create a temporary file in the destination folder".to_string(),
    })
}

/// Replaces an existing resolved target with the temporary file. Windows uses
/// `ReplaceFileW` so the target's security descriptor, alternate data streams,
/// hidden/system attributes and creation time are preserved.
#[cfg(windows)]
fn replace_existing_file(
    replaced: &Path,
    replacement: &Path,
    display: &Path,
) -> Result<(), SaveError> {
    use windows::Win32::Storage::FileSystem::{REPLACE_FILE_FLAGS, ReplaceFileW};
    use windows::core::PCWSTR;

    let replaced_wide: Vec<u16> = replaced
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let replacement_wide: Vec<u16> = replacement
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: Both paths are NUL-terminated UTF-16 buffers that outlive the
    // call. `lpBackupFileName` is null, no exclude/reserved ranges are passed,
    // and no flags are set (no silent IGNORE flags, no unsupported
    // REPLACEFILE_WRITE_THROUGH). `replaced` exists and is not a link because
    // it was resolved just before this call.
    let result = unsafe {
        ReplaceFileW(
            PCWSTR(replaced_wide.as_ptr()),
            PCWSTR(replacement_wide.as_ptr()),
            PCWSTR::null(),
            REPLACE_FILE_FLAGS(0),
            None,
            None,
        )
    };
    result.map_err(|error| map_replace_error(display, replacement, &error))
}

#[cfg(not(windows))]
fn replace_existing_file(
    replaced: &Path,
    replacement: &Path,
    display: &Path,
) -> Result<(), SaveError> {
    fs::rename(replacement, replaced).map_err(|error| map_save_io(display, error))
}

#[cfg(windows)]
fn map_replace_error(
    display: &Path,
    replacement: &Path,
    error: &windows::core::Error,
) -> SaveError {
    let hresult = error.code().0 as u32;
    let win32 = if hresult & 0xFFFF_0000 == 0x8007_0000 {
        Some(hresult & 0xFFFF)
    } else {
        None
    };
    match win32 {
        Some(2) => SaveError::Conflict(ConflictKind::DeletedExternally),
        Some(5 | 32 | 33) => SaveError::PermissionDenied(display.to_path_buf()),
        Some(1175) => SaveError::ReplaceRemoveFailed {
            path: display.to_path_buf(),
            temp: PathBuf::from(display_path(replacement)),
        },
        Some(1176) => SaveError::ReplaceMoveFailed {
            path: display.to_path_buf(),
            temp: PathBuf::from(display_path(replacement)),
        },
        Some(1177) => SaveError::ReplaceIncomplete {
            path: display.to_path_buf(),
            temp: PathBuf::from(display_path(replacement)),
        },
        _ => SaveError::Io {
            path: display.to_path_buf(),
            message: error.to_string(),
        },
    }
}

fn map_read_io(path: &Path, error: io::Error) -> ReadFileError {
    match error.kind() {
        io::ErrorKind::NotFound => ReadFileError::NotFound(path.to_path_buf()),
        io::ErrorKind::PermissionDenied => ReadFileError::PermissionDenied(path.to_path_buf()),
        // Windows reports sharing violations (32) and lock violations (33)
        // when another process holds the file exclusively.
        _ if is_windows_access_error(&error) => ReadFileError::PermissionDenied(path.to_path_buf()),
        _ => ReadFileError::Io {
            path: path.to_path_buf(),
            message: error.to_string(),
        },
    }
}

fn map_save_io(path: &Path, error: io::Error) -> SaveError {
    match error.kind() {
        io::ErrorKind::NotFound => SaveError::ParentMissing(path.to_path_buf()),
        io::ErrorKind::PermissionDenied => SaveError::PermissionDenied(path.to_path_buf()),
        _ if is_windows_access_error(&error) => SaveError::PermissionDenied(path.to_path_buf()),
        _ => SaveError::Io {
            path: path.to_path_buf(),
            message: error.to_string(),
        },
    }
}

fn is_windows_access_error(error: &io::Error) -> bool {
    cfg!(windows) && matches!(error.raw_os_error(), Some(32 | 33))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crlf_is_normalized_and_restored_without_touching_unicode() {
        let normalized = normalize_newlines("Привет\r\nмир 😀\r\n");
        assert_eq!(normalized, "Привет\nмир 😀\n");
        let bytes = encode_text(&normalized, LineEnding::Crlf, TextEncoding::Utf8);
        assert_eq!(String::from_utf8(bytes).unwrap(), "Привет\r\nмир 😀\r\n");
    }

    #[test]
    fn lone_carriage_returns_are_treated_as_line_breaks() {
        assert_eq!(normalize_newlines("a\rb\r\nc\nd"), "a\nb\nc\nd");
        assert_eq!(
            encode_text("a\r\nb\rc", LineEnding::Lf, TextEncoding::Utf8),
            b"a\nb\nc"
        );
    }

    #[test]
    fn utf8_bom_is_added_and_counted_once() {
        assert_eq!(
            encode_text("hi", LineEnding::Lf, TextEncoding::Utf8Bom),
            b"\xEF\xBB\xBFhi"
        );
        assert_eq!(
            encode_text("", LineEnding::Lf, TextEncoding::Utf8Bom),
            b"\xEF\xBB\xBF"
        );
    }

    #[test]
    fn the_dominant_line_ending_is_detected() {
        assert_eq!(detect_line_ending("a\r\nb\r\n"), LineEnding::Crlf);
        assert_eq!(detect_line_ending("a\nb\n"), LineEnding::Lf);
        assert_eq!(detect_line_ending("a\r\nb\nc\r\n"), LineEnding::Crlf);
        assert_eq!(detect_line_ending("a\nb\r\nc\n"), LineEnding::Lf);
        assert_eq!(detect_line_ending("no newlines"), LineEnding::DEFAULT);
    }

    #[test]
    fn unsupported_boms_are_named_before_binary_detection() {
        let path = Path::new("x.txt");
        assert_eq!(
            detect_encoding(path, &[0xFF, 0xFE, 0x41, 0x00]).unwrap_err(),
            ReadFileError::UnsupportedEncoding {
                path: PathBuf::from("x.txt"),
                encoding: "UTF-16"
            }
        );
        assert_eq!(
            detect_encoding(path, &[0xFF, 0xFE, 0x00, 0x00, 0x41, 0x00, 0x00, 0x00]).unwrap_err(),
            ReadFileError::UnsupportedEncoding {
                path: PathBuf::from("x.txt"),
                encoding: "UTF-32"
            }
        );
        assert_eq!(
            detect_encoding(path, b"abc\0def").unwrap_err(),
            ReadFileError::Binary(PathBuf::from("x.txt"))
        );
    }

    #[test]
    fn password_and_url_style_ascii_are_ordinary_text() {
        let (encoding, payload) = detect_encoding(Path::new("x"), b"p@ss:word = 1").unwrap();
        assert_eq!(encoding, TextEncoding::Utf8);
        assert_eq!(payload, b"p@ss:word = 1");
    }

    #[cfg(windows)]
    #[test]
    fn replace_file_errors_are_mapped_and_keep_the_new_text_file() {
        let display = Path::new(r"C:\notes\doc.txt");
        let temp = Path::new(r"C:\notes\.doc.txt.rustypad-1-0.tmp");
        let map = |code: u32| {
            let error =
                windows::core::Error::from_hresult(windows::core::HRESULT::from_win32(code));
            map_replace_error(display, temp, &error)
        };

        assert_eq!(
            map(2),
            SaveError::Conflict(ConflictKind::DeletedExternally),
            "a target that vanished before ReplaceFileW is a conflict, not ParentMissing"
        );
        for code in [5, 32, 33] {
            assert_eq!(
                map(code),
                SaveError::PermissionDenied(display.to_path_buf())
            );
        }
        assert_eq!(
            map(1175),
            SaveError::ReplaceRemoveFailed {
                path: display.to_path_buf(),
                temp: temp.to_path_buf(),
            }
        );
        assert_eq!(
            map(1176),
            SaveError::ReplaceMoveFailed {
                path: display.to_path_buf(),
                temp: temp.to_path_buf(),
            }
        );
        assert_eq!(
            map(1177),
            SaveError::ReplaceIncomplete {
                path: display.to_path_buf(),
                temp: temp.to_path_buf(),
            }
        );
        for code in [1175, 1176, 1177] {
            let error = map(code);
            assert!(error.keeps_temporary_file());
            assert!(
                error
                    .user_message()
                    .contains(temp.to_string_lossy().as_ref())
            );
        }
        let other = map(1234);
        assert!(matches!(other, SaveError::Io { .. }));
        assert!(!other.keeps_temporary_file());
        assert!(!map(2).keeps_temporary_file());

        let verbatim = Path::new(r"\\?\C:\notes\.doc.txt.rustypad-1-0.tmp");
        let error = map_replace_error(
            display,
            verbatim,
            &windows::core::Error::from_hresult(windows::core::HRESULT::from_win32(1176)),
        );
        let SaveError::ReplaceMoveFailed { temp, .. } = error else {
            panic!("expected ReplaceMoveFailed");
        };
        assert_eq!(temp, Path::new(r"C:\notes\.doc.txt.rustypad-1-0.tmp"));
    }

    #[test]
    fn display_paths_strip_windows_verbatim_prefixes() {
        assert_eq!(
            display_path(Path::new(r"\\?\C:\Notes\файл.txt")),
            r"C:\Notes\файл.txt"
        );
        assert_eq!(
            display_path(Path::new(r"\\?\UNC\server\share\Notes")),
            r"\\server\share\Notes"
        );
        assert_eq!(display_path(Path::new(r"C:\Notes")), r"C:\Notes");
    }
}
