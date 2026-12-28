//! Native Windows Open and Save As dialogs.
//!
//! The modern Common Item Dialogs (`IFileOpenDialog` / `IFileSaveDialog` from
//! the Windows Shell) are used through the official `windows` crate. They are
//! modal to the rustypad window, support Unicode paths, localized titles and
//! filters, an initial folder and file name, and the standard overwrite
//! prompt. Because these are the modern COM dialogs, RustyFiles' optional
//! per-user "Open / Save dialogs" integration can present its own picker
//! instead when the user has enabled it; otherwise Windows' own dialog is
//! shown. (That integration is not a documented add-on API; rustypad simply
//! uses the standard Windows dialogs.)
//!
//! That optional hook runs inside this process and inherits its environment
//! unchanged. rustypad does not clear or rewrite RustyFiles instance-isolation
//! variables, so picker routing stays in the launching RustyFiles instance or
//! configuration; `RUSTYFILES_LOOK` is read normally as inherited.
//!
//! Each dialog runs on a dedicated STA thread while the caller waits on a GPUI
//! background task, keeping the UI thread free. `Ok(None)` means the user
//! cancelled. Failures to initialize COM, create, configure or show the
//! dialog, or read its result are reported as [`FileDialogError`]. On
//! non-Windows targets the functions return `Ok(None)` until native
//! macOS/Linux pickers are added.

use thiserror::Error;

/// Why a native file dialog could not be completed.
///
/// This is only for genuine failures; the user cancelling a dialog is
/// `Ok(None)`. The detail is a short technical description (never document
/// contents).
#[derive(Clone, Debug, Error, PartialEq, Eq)]
#[error("{detail}")]
pub struct FileDialogError {
    detail: String,
}

impl FileDialogError {
    /// Creates an error with a short technical description.
    pub fn new(detail: impl Into<String>) -> Self {
        Self {
            detail: detail.into(),
        }
    }

    /// Short technical description for diagnostics.
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::{OsString, c_void};
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::{Path, PathBuf};

    use super::FileDialogError;

    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance,
        CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FILEOPENDIALOGOPTIONS, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR,
        FOS_NOREADONLYRETURN, FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST, FileOpenDialog,
        FileSaveDialog, IFileDialog, IFileOpenDialog, IFileSaveDialog, IShellItem,
        SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
    };
    use windows::core::{PCWSTR, PWSTR};

    const TEXT_FILTER_SPEC: &str = "*.txt;*.md;*.log;*.csv;*.json;*.toml;*.xml;*.yaml;*.yml";
    const ALL_FILES_SPEC: &str = "*.*";

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Converts a folder path to NUL-terminated UTF-16 for
    /// `SHCreateItemFromParsingName`, which rejects `\\?\` verbatim paths.
    /// `\\?\UNC\server\share` becomes `\\server\share` and `\\?\C:\...`
    /// becomes `C:\...`.
    fn shell_parsing_path(path: &Path) -> Vec<u16> {
        const VERBATIM: [u16; 4] = [b'\\' as u16, b'\\' as u16, b'?' as u16, b'\\' as u16];
        const UNC: [u16; 4] = [b'U' as u16, b'N' as u16, b'C' as u16, b'\\' as u16];
        let units: Vec<u16> = path.as_os_str().encode_wide().collect();
        let normalized = if units.starts_with(&VERBATIM) {
            let rest = &units[VERBATIM.len()..];
            let is_unc = rest.len() >= UNC.len()
                && rest[..UNC.len()]
                    .iter()
                    .zip(UNC.iter())
                    .all(|(unit, expected)| {
                        *unit < 128
                            && *expected < 128
                            && (*unit as u8).eq_ignore_ascii_case(&(*expected as u8))
                    });
            if is_unc {
                let mut out = vec![b'\\' as u16, b'\\' as u16];
                out.extend_from_slice(&rest[UNC.len()..]);
                out
            } else {
                rest.to_vec()
            }
        } else {
            units
        };
        normalized.into_iter().chain(std::iter::once(0)).collect()
    }

    /// One filter pair with owned, NUL-terminated UTF-16 buffers. The buffers
    /// must stay alive while `COMDLG_FILTERSPEC` pointers refer to them.
    struct Filter {
        name: Vec<u16>,
        spec: Vec<u16>,
    }

    impl Filter {
        fn new(name: &str, spec: &str) -> Self {
            Self {
                name: wide(name),
                spec: wide(spec),
            }
        }
    }

    fn filter_specs(filters: &[Filter]) -> Vec<COMDLG_FILTERSPEC> {
        filters
            .iter()
            .map(|filter| COMDLG_FILTERSPEC {
                pszName: PCWSTR(filter.name.as_ptr()),
                pszSpec: PCWSTR(filter.spec.as_ptr()),
            })
            .collect()
    }

    /// Calls `CoUninitialize` when dropped after a successful
    /// `CoInitializeEx` on this same thread.
    struct ComGuard;

    impl Drop for ComGuard {
        fn drop(&mut self) {
            // SAFETY: Constructed only after `CoInitializeEx` succeeded on
            // this thread, and it is dropped exactly once.
            unsafe { CoUninitialize() };
        }
    }

    fn owner_hwnd(owner: Option<isize>) -> Option<HWND> {
        owner.map(|raw| HWND(raw as *mut c_void))
    }

    /// `HRESULT_FROM_WIN32(ERROR_CANCELLED)`: the user closed or cancelled the
    /// dialog.
    const HRESULT_CANCELLED: u32 = 0x8007_04C7;

    fn is_dialog_cancelled(error: &windows::core::Error) -> bool {
        error.code().0 as u32 == HRESULT_CANCELLED
    }

    /// Runs `f` on a fresh STA thread with COM initialized.
    fn on_sta_thread(
        f: impl FnOnce() -> Result<Option<PathBuf>, FileDialogError> + Send + 'static,
    ) -> Result<Option<PathBuf>, FileDialogError> {
        let worker = std::thread::Builder::new()
            .name("rustypad-file-dialog".to_string())
            .spawn(move || {
                // SAFETY: This is a fresh thread that does not use COM before
                // this call. A successful `CoInitializeEx` is balanced by the
                // `ComGuard` before the thread exits or unwinds.
                let init = unsafe {
                    CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)
                };
                if init.is_err() {
                    return Err(FileDialogError::new(format!(
                        "CoInitializeEx failed (0x{:08X}): {}",
                        init.0,
                        init.message()
                    )));
                }
                let _com = ComGuard;
                f()
            })
            .map_err(|error| {
                FileDialogError::new(format!("could not start the file dialog thread: {error}"))
            })?;
        worker
            .join()
            .map_err(|_| FileDialogError::new("the file dialog thread stopped unexpectedly"))?
    }

    /// Applies the localized title, filters, initial folder/file name, and
    /// dialog options shared by Open and Save As.
    ///
    /// # Safety
    /// The caller must have initialized COM on this thread (STA) and the
    /// dialog must be a valid `IFileDialog` proxy created on this thread.
    unsafe fn configure_dialog(
        dialog: &IFileDialog,
        title: &str,
        file_name: Option<&str>,
        start_dir: Option<&Path>,
        filters: &[Filter],
        required_options: FILEOPENDIALOGOPTIONS,
    ) -> windows::core::Result<()> {
        let title_wide = wide(title);
        // SAFETY: `title_wide` is NUL-terminated and outlives the call.
        unsafe { dialog.SetTitle(PCWSTR(title_wide.as_ptr()))? };

        let specs = filter_specs(filters);
        // SAFETY: `specs` points into `filters`, whose UTF-16 buffers are
        // NUL-terminated and stay alive until after `Show` returns.
        unsafe { dialog.SetFileTypes(&specs)? };
        // SAFETY: 1 is the first registered filter.
        unsafe { dialog.SetFileTypeIndex(1)? };

        if let Some(name) = file_name {
            let name_wide = wide(name);
            // SAFETY: `name_wide` is NUL-terminated and outlives the call.
            unsafe { dialog.SetFileName(PCWSTR(name_wide.as_ptr()))? };
        }

        if let Some(dir) = start_dir.filter(|dir| dir.is_dir()) {
            let dir_wide = shell_parsing_path(dir);
            // SAFETY: `dir_wide` is NUL-terminated and outlives the call.
            // Failure to create a shell item (for example a folder that
            // vanished) simply leaves Windows' default starting folder.
            if let Ok(item) = unsafe {
                SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(dir_wide.as_ptr()), None)
            } {
                // SAFETY: `item` is a valid shell item on this thread.
                let _ = unsafe { dialog.SetFolder(&item) };
            }
        }

        // Preserve Windows' defaults (for example the overwrite prompt on Save
        // dialogs) and add our required flags.
        // SAFETY: `dialog` is a valid IFileDialog proxy on this STA thread.
        let current = unsafe { dialog.GetOptions() }.unwrap_or_default();
        // SAFETY: Valid dialog proxy on this thread.
        unsafe { dialog.SetOptions(current | required_options)? };
        Ok(())
    }

    /// Reads the selected filesystem path from a shell item.
    fn item_path(item: &IShellItem) -> Result<PathBuf, FileDialogError> {
        // SAFETY: `item` is a valid shell item. A successful
        // `GetDisplayName` returns a NUL-terminated UTF-16 string allocated
        // with the COM task allocator, freed below.
        let name: PWSTR = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }
            .map_err(|error| FileDialogError::new(format!("GetDisplayName failed: {error}")))?;
        // SAFETY: `name` is a valid NUL-terminated COM-allocated string until
        // `CoTaskMemFree`; it is copied before being freed.
        unsafe {
            let units = name.as_wide();
            let result = if units.is_empty() {
                Err(FileDialogError::new(
                    "the file dialog returned an empty path",
                ))
            } else {
                Ok(PathBuf::from(OsString::from_wide(units)))
            };
            CoTaskMemFree(Some(name.0 as *const c_void));
            result
        }
    }

    pub fn pick_open(
        owner: Option<isize>,
        start_dir: Option<PathBuf>,
        title: String,
        text_filter_label: String,
        all_files_label: String,
    ) -> Result<Option<PathBuf>, FileDialogError> {
        on_sta_thread(move || run_open(owner, start_dir, title, text_filter_label, all_files_label))
    }

    fn run_open(
        owner: Option<isize>,
        start_dir: Option<PathBuf>,
        title: String,
        text_filter_label: String,
        all_files_label: String,
    ) -> Result<Option<PathBuf>, FileDialogError> {
        // SAFETY: COM is initialized on this STA thread. `CoCreateInstance`
        // creates the standard File Open dialog.
        let dialog: IFileOpenDialog =
            unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.map_err(
                |error| FileDialogError::new(format!("CoCreateInstance failed: {error}")),
            )?;
        let filters = [
            Filter::new(&text_filter_label, TEXT_FILTER_SPEC),
            Filter::new(&all_files_label, ALL_FILES_SPEC),
        ];
        let options = FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR;
        // SAFETY: COM is initialized on this STA thread and `dialog` is a
        // valid IFileOpenDialog proxy created on this thread.
        unsafe {
            configure_dialog(
                &dialog,
                &title,
                None,
                start_dir.as_deref(),
                &filters,
                options,
            )
        }
        .map_err(|error| {
            FileDialogError::new(format!("configuring the Open dialog failed: {error}"))
        })?;
        // SAFETY: `dialog` is a valid dialog proxy on this thread. `Show`
        // blocks modally until the user accepts or cancels; on cancel it
        // returns `HRESULT_FROM_WIN32(ERROR_CANCELLED)`, treated as `Ok(None)`.
        match unsafe { dialog.Show(owner_hwnd(owner)) } {
            Ok(()) => {}
            Err(error) if is_dialog_cancelled(&error) => return Ok(None),
            Err(error) => {
                return Err(FileDialogError::new(format!(
                    "showing the Open dialog failed: {error}"
                )));
            }
        }
        // SAFETY: `Show` succeeded, so the dialog holds a result, and
        // `dialog` is a valid proxy on this STA thread.
        let item = unsafe { dialog.GetResult() }
            .map_err(|error| FileDialogError::new(format!("GetResult failed: {error}")))?;
        item_path(&item).map(Some)
    }

    pub fn pick_save(
        owner: Option<isize>,
        suggested_name: &str,
        start_dir: Option<PathBuf>,
        title: String,
        all_files_label: String,
    ) -> Result<Option<PathBuf>, FileDialogError> {
        let suggested_name = suggested_name.to_string();
        on_sta_thread(move || run_save(owner, suggested_name, start_dir, title, all_files_label))
    }

    fn run_save(
        owner: Option<isize>,
        suggested_name: String,
        start_dir: Option<PathBuf>,
        title: String,
        all_files_label: String,
    ) -> Result<Option<PathBuf>, FileDialogError> {
        // SAFETY: COM is initialized on this STA thread. `CoCreateInstance`
        // creates the standard File Save dialog.
        let dialog: IFileSaveDialog =
            unsafe { CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER) }.map_err(
                |error| FileDialogError::new(format!("CoCreateInstance failed: {error}")),
            )?;
        // A single "All files" filter keeps every text extension valid; the
        // suggested name already carries .txt for new documents. No default
        // extension is forced, so an explicitly chosen extension is kept.
        let filters = [Filter::new(&all_files_label, ALL_FILES_SPEC)];
        let options = FOS_FORCEFILESYSTEM
            | FOS_OVERWRITEPROMPT
            | FOS_PATHMUSTEXIST
            | FOS_NOCHANGEDIR
            | FOS_NOREADONLYRETURN;
        // SAFETY: COM is initialized on this STA thread and `dialog` is a
        // valid IFileSaveDialog proxy created on this thread.
        unsafe {
            configure_dialog(
                &dialog,
                &title,
                Some(&suggested_name),
                start_dir.as_deref(),
                &filters,
                options,
            )
        }
        .map_err(|error| {
            FileDialogError::new(format!("configuring the Save dialog failed: {error}"))
        })?;
        // SAFETY: `dialog` is a valid dialog proxy on this thread. `Show`
        // blocks modally until the user accepts or cancels; the overwrite
        // prompt is handled by the dialog before it returns a path. Cancelling
        // returns `HRESULT_FROM_WIN32(ERROR_CANCELLED)`, treated as `Ok(None)`.
        match unsafe { dialog.Show(owner_hwnd(owner)) } {
            Ok(()) => {}
            Err(error) if is_dialog_cancelled(&error) => return Ok(None),
            Err(error) => {
                return Err(FileDialogError::new(format!(
                    "showing the Save dialog failed: {error}"
                )));
            }
        }
        // SAFETY: `Show` succeeded, so the dialog holds a result, and
        // `dialog` is a valid proxy on this STA thread.
        let item = unsafe { dialog.GetResult() }
            .map_err(|error| FileDialogError::new(format!("GetResult failed: {error}")))?;
        item_path(&item).map(Some)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn filter_specs_point_at_terminated_utf16_strings() {
            let filters = [
                Filter::new("Текстовые файлы", "*.txt;*.md"),
                Filter::new("All files", "*.*"),
            ];
            let specs = filter_specs(&filters);
            assert_eq!(specs.len(), 2);
            // SAFETY: every pointer in `specs` points into `filters` buffers
            // that are still alive and NUL-terminated.
            unsafe {
                assert_eq!(specs[0].pszName.to_string().unwrap(), "Текстовые файлы");
                assert_eq!(specs[0].pszSpec.to_string().unwrap(), "*.txt;*.md");
                assert_eq!(specs[1].pszName.to_string().unwrap(), "All files");
                assert_eq!(specs[1].pszSpec.to_string().unwrap(), "*.*");
            }
        }

        #[test]
        fn wide_helpers_are_nul_terminated_and_keep_unicode() {
            let text = wide("Привет 😀");
            assert_eq!(text.last(), Some(&0));
            assert_eq!(
                OsString::from_wide(&text[..text.len() - 1]),
                OsString::from("Привет 😀")
            );
            let path = shell_parsing_path(Path::new(r"C:\Заметки\файл.txt"));
            assert_eq!(path.last(), Some(&0));
            assert_eq!(
                OsString::from_wide(&path[..path.len() - 1]),
                OsString::from(r"C:\Заметки\файл.txt")
            );
        }

        #[test]
        fn owner_handle_conversion_is_null_safe() {
            assert!(owner_hwnd(None).is_none());
            assert_eq!(owner_hwnd(Some(42)).unwrap().0 as isize, 42);
        }

        #[test]
        fn shell_parsing_paths_strip_verbatim_prefixes() {
            fn text(units: &[u16]) -> String {
                assert_eq!(units.last(), Some(&0));
                OsString::from_wide(&units[..units.len() - 1])
                    .to_string_lossy()
                    .into_owned()
            }
            assert_eq!(
                text(&shell_parsing_path(Path::new(r"\\?\C:\Notes\файл"))),
                r"C:\Notes\файл"
            );
            assert_eq!(
                text(&shell_parsing_path(Path::new(
                    r"\\?\UNC\server\share\Notes"
                ))),
                r"\\server\share\Notes"
            );
            assert_eq!(
                text(&shell_parsing_path(Path::new(r"C:\Notes"))),
                r"C:\Notes"
            );
        }

        #[test]
        fn dialog_cancel_hresult_is_detected() {
            let cancelled =
                windows::core::Error::from_hresult(windows::core::HRESULT::from_win32(1223));
            assert_eq!(cancelled.code().0 as u32, 0x8007_04C7);
            assert!(is_dialog_cancelled(&cancelled));

            let denied = windows::core::Error::from_hresult(windows::core::HRESULT::from_win32(5));
            assert_eq!(denied.code().0 as u32, 0x8007_0005);
            assert!(!is_dialog_cancelled(&denied));
        }
    }
}

/// Opaque owner window identifier for a modal file dialog.
#[cfg(windows)]
pub type DialogOwner = isize;

/// Opaque owner window identifier (unused until non-Windows dialogs exist).
#[cfg(not(windows))]
pub type DialogOwner = ();

/// Returns the user's Documents folder (or profile folder) as the starting
/// location for native pickers when no file is open yet.
#[cfg(windows)]
pub fn default_start_dir() -> Option<std::path::PathBuf> {
    use std::ffi::{OsString, c_void};
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Documents, KF_FLAG_DEFAULT, SHGetKnownFolderPath};

    // SAFETY: SHGetKnownFolderPath returns a COM-allocated UTF-16 string that
    // is copied immediately and then released with CoTaskMemFree.
    let documents = unsafe {
        SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None)
            .ok()
            .map(|name| {
                let units = name.as_wide().to_vec();
                CoTaskMemFree(Some(name.0 as *const c_void));
                std::path::PathBuf::from(OsString::from_wide(&units))
            })
    };
    documents.filter(|path| path.is_dir()).or_else(|| {
        std::env::var_os("USERPROFILE")
            .map(std::path::PathBuf::from)
            .filter(|path| path.is_dir())
    })
}

/// Starting folder for native pickers (not implemented off Windows yet).
#[cfg(not(windows))]
pub fn default_start_dir() -> Option<std::path::PathBuf> {
    None
}

/// Extracts the native owner window from a GPUI window.
#[cfg(windows)]
pub fn owner_of(window: &gpui::Window) -> Option<DialogOwner> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
        _ => None,
    }
}

/// Extracts the native owner window from a GPUI window.
#[cfg(not(windows))]
pub fn owner_of(_window: &gpui::Window) -> Option<DialogOwner> {
    None
}

/// Shows the native Open dialog and returns the chosen file, if any.
///
/// `Ok(None)` means the user cancelled; `Err` reports a dialog failure.
#[cfg(windows)]
pub fn pick_open_file(
    owner: Option<DialogOwner>,
    start_dir: Option<std::path::PathBuf>,
    title: &str,
    text_filter_label: &str,
    all_files_label: &str,
) -> Result<Option<std::path::PathBuf>, FileDialogError> {
    imp::pick_open(
        owner,
        start_dir,
        title.to_string(),
        text_filter_label.to_string(),
        all_files_label.to_string(),
    )
}

/// Shows the native Open dialog and returns the chosen file, if any.
///
/// `Ok(None)` means no native picker exists off Windows.
#[cfg(not(windows))]
pub fn pick_open_file(
    _owner: Option<DialogOwner>,
    _start_dir: Option<std::path::PathBuf>,
    _title: &str,
    _text_filter_label: &str,
    _all_files_label: &str,
) -> Result<Option<std::path::PathBuf>, FileDialogError> {
    Ok(None)
}

/// Shows the native Save As dialog and returns the chosen path, if any.
///
/// `Ok(None)` means the user cancelled; `Err` reports a dialog failure.
#[cfg(windows)]
pub fn pick_save_file(
    owner: Option<DialogOwner>,
    suggested_name: &str,
    start_dir: Option<std::path::PathBuf>,
    title: &str,
    all_files_label: &str,
) -> Result<Option<std::path::PathBuf>, FileDialogError> {
    imp::pick_save(
        owner,
        suggested_name,
        start_dir,
        title.to_string(),
        all_files_label.to_string(),
    )
}

/// Shows the native Save As dialog and returns the chosen path, if any.
///
/// `Ok(None)` means no native picker exists off Windows.
#[cfg(not(windows))]
pub fn pick_save_file(
    _owner: Option<DialogOwner>,
    _suggested_name: &str,
    _start_dir: Option<std::path::PathBuf>,
    _title: &str,
    _all_files_label: &str,
) -> Result<Option<std::path::PathBuf>, FileDialogError> {
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_errors_keep_their_detail() {
        let error = FileDialogError::new("dialog creation failed");
        assert_eq!(error.detail(), "dialog creation failed");
        assert_eq!(error.to_string(), "dialog creation failed");
        assert_eq!(error.clone(), error);
    }

    #[cfg(not(windows))]
    #[test]
    fn non_windows_dialogs_report_cancel_until_pickers_exist() {
        assert_eq!(
            pick_open_file(None, None, "Open", "Text files", "All files"),
            Ok(None)
        );
        assert_eq!(
            pick_save_file(None, "Untitled.txt", None, "Save As", "All files"),
            Ok(None)
        );
    }
}
