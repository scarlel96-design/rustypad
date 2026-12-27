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
//! Each dialog runs on a dedicated STA thread while the caller waits on a GPUI
//! background task, keeping the UI thread free. On non-Windows targets the
//! functions return `None` until native macOS/Linux pickers are added.

#[cfg(windows)]
mod imp {
    use std::ffi::{OsString, c_void};
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::{Path, PathBuf};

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

    fn owner_hwnd(owner: Option<isize>) -> Option<HWND> {
        owner.map(|raw| HWND(raw as *mut c_void))
    }

    /// Runs `f` on a fresh STA thread with COM initialized.
    fn on_sta_thread(f: impl FnOnce() -> Option<PathBuf> + Send + 'static) -> Option<PathBuf> {
        let worker = std::thread::Builder::new()
            .name("rustypad-file-dialog".to_string())
            .spawn(move || {
                // SAFETY: This is a fresh thread that does not use COM before
                // this call. A successful CoInitializeEx must be balanced by
                // CoUninitialize before the thread exits.
                unsafe {
                    let init =
                        CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE);
                    if init.is_err() {
                        return None;
                    }
                    let result = f();
                    CoUninitialize();
                    result
                }
            })
            .ok()?;
        worker.join().ok().flatten()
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
    fn item_path(item: &IShellItem) -> Option<PathBuf> {
        // SAFETY: `item` is a valid shell item. A successful
        // `GetDisplayName` returns a NUL-terminated UTF-16 string allocated
        // with the COM task allocator, freed below.
        let name: PWSTR = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }.ok()?;
        // SAFETY: `name` is a valid NUL-terminated COM-allocated string until
        // `CoTaskMemFree`; it is copied before being freed.
        unsafe {
            let units = name.as_wide();
            let path = if units.is_empty() {
                None
            } else {
                Some(PathBuf::from(OsString::from_wide(units)))
            };
            CoTaskMemFree(Some(name.0 as *const c_void));
            path
        }
    }

    pub fn pick_open(
        owner: Option<isize>,
        start_dir: Option<PathBuf>,
        title: String,
        text_filter_label: String,
        all_files_label: String,
    ) -> Option<PathBuf> {
        on_sta_thread(move || run_open(owner, start_dir, title, text_filter_label, all_files_label))
    }

    fn run_open(
        owner: Option<isize>,
        start_dir: Option<PathBuf>,
        title: String,
        text_filter_label: String,
        all_files_label: String,
    ) -> Option<PathBuf> {
        // SAFETY: COM is initialized on this STA thread. `CoCreateInstance`
        // creates the standard File Open dialog; a failure returns no path.
        let dialog: IFileOpenDialog =
            unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.ok()?;
        let filters = [
            Filter::new(&text_filter_label, TEXT_FILTER_SPEC),
            Filter::new(&all_files_label, ALL_FILES_SPEC),
        ];
        let options = FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR;
        // SAFETY: COM is initialized on this STA thread and `dialog` is a
        // valid IFileOpenDialog proxy created on this thread.
        if unsafe {
            configure_dialog(
                &dialog,
                &title,
                None,
                start_dir.as_deref(),
                &filters,
                options,
            )
        }
        .is_err()
        {
            return None;
        }
        // SAFETY: `dialog` is a valid dialog proxy on this thread. `Show`
        // blocks modally until the user accepts or cancels; on cancel it
        // returns `HRESULT_FROM_WIN32(ERROR_CANCELLED)`, treated as no pick.
        if unsafe { dialog.Show(owner_hwnd(owner)) }.is_err() {
            return None;
        }
        // SAFETY: `Show` succeeded, so the dialog holds a result, and
        // `dialog` is a valid proxy on this STA thread.
        let item = unsafe { dialog.GetResult() }.ok()?;
        item_path(&item)
    }

    pub fn pick_save(
        owner: Option<isize>,
        suggested_name: &str,
        start_dir: Option<PathBuf>,
        title: String,
        all_files_label: String,
    ) -> Option<PathBuf> {
        let suggested_name = suggested_name.to_string();
        on_sta_thread(move || run_save(owner, suggested_name, start_dir, title, all_files_label))
    }

    fn run_save(
        owner: Option<isize>,
        suggested_name: String,
        start_dir: Option<PathBuf>,
        title: String,
        all_files_label: String,
    ) -> Option<PathBuf> {
        // SAFETY: COM is initialized on this STA thread. `CoCreateInstance`
        // creates the standard File Save dialog; a failure returns no path.
        let dialog: IFileSaveDialog =
            unsafe { CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER) }.ok()?;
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
        if unsafe {
            configure_dialog(
                &dialog,
                &title,
                Some(&suggested_name),
                start_dir.as_deref(),
                &filters,
                options,
            )
        }
        .is_err()
        {
            return None;
        }
        // SAFETY: `dialog` is a valid dialog proxy on this thread. `Show`
        // blocks modally until the user accepts or cancels; the overwrite
        // prompt is handled by the dialog before it returns a path.
        if unsafe { dialog.Show(owner_hwnd(owner)) }.is_err() {
            return None;
        }
        // SAFETY: `Show` succeeded, so the dialog holds a result, and
        // `dialog` is a valid proxy on this STA thread.
        let item = unsafe { dialog.GetResult() }.ok()?;
        item_path(&item)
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
    }
}

/// Opaque owner window identifier for a modal file dialog.
#[cfg(windows)]
pub type DialogOwner = isize;

/// Opaque owner window identifier (unused until non-Windows dialogs exist).
#[cfg(not(windows))]
pub type DialogOwner = ();

/// RustyFiles instance-isolation variables inherited by an add-on process.
const PICKER_SESSION_VARS: [&str; 3] = [
    "RUSTYFILES_CONFIG_DIR",
    "RUSTYFILES_INSTANCE",
    "RUSTYFILES_MULTI_INSTANCE",
];

/// Removes RustyFiles instance-isolation variables from this process so the
/// optional RustyFiles Open/Save picker reaches the user's normal RustyFiles
/// session.
///
/// The picker hook runs inside this process and launches
/// `rustyfiles.exe --pick` with rustypad's environment. When rustypad itself
/// was started by an isolated/test RustyFiles copy or a multi-instance launch,
/// those inherited variables would send the picker into a separate instance
/// group or disable forwarding. Call this once at startup before any threads
/// exist. `RUSTYFILES_LOOK` is intentionally left alone.
pub(crate) fn use_default_picker_session() {
    for name in PICKER_SESSION_VARS {
        if std::env::var_os(name).is_some() {
            // SAFETY: `app::run` calls this once on the main thread before
            // GPUI or any other worker thread is started, so no other thread
            // can read or modify the process environment concurrently.
            unsafe { std::env::remove_var(name) };
        }
    }
}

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
#[cfg(windows)]
pub fn pick_open_file(
    owner: Option<DialogOwner>,
    start_dir: Option<std::path::PathBuf>,
    title: &str,
    text_filter_label: &str,
    all_files_label: &str,
) -> Option<std::path::PathBuf> {
    imp::pick_open(
        owner,
        start_dir,
        title.to_string(),
        text_filter_label.to_string(),
        all_files_label.to_string(),
    )
}

/// Shows the native Open dialog and returns the chosen file, if any.
#[cfg(not(windows))]
pub fn pick_open_file(
    _owner: Option<DialogOwner>,
    _start_dir: Option<std::path::PathBuf>,
    _title: &str,
    _text_filter_label: &str,
    _all_files_label: &str,
) -> Option<std::path::PathBuf> {
    None
}

/// Shows the native Save As dialog and returns the chosen path, if any.
#[cfg(windows)]
pub fn pick_save_file(
    owner: Option<DialogOwner>,
    suggested_name: &str,
    start_dir: Option<std::path::PathBuf>,
    title: &str,
    all_files_label: &str,
) -> Option<std::path::PathBuf> {
    imp::pick_save(
        owner,
        suggested_name,
        start_dir,
        title.to_string(),
        all_files_label.to_string(),
    )
}

/// Shows the native Save As dialog and returns the chosen path, if any.
#[cfg(not(windows))]
pub fn pick_save_file(
    _owner: Option<DialogOwner>,
    _suggested_name: &str,
    _start_dir: Option<std::path::PathBuf>,
    _title: &str,
    _all_files_label: &str,
) -> Option<std::path::PathBuf> {
    None
}
