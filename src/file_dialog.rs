//! Native Windows Open and Save As dialogs.
//!
//! The classic Explorer-style common dialogs (`GetOpenFileNameW` /
//! `GetSaveFileNameW` from `comdlg32`) are used directly through the official
//! `windows` crate. They are modal to the rustypad window, support Unicode and
//! long buffers, and work reliably across Windows 11 builds. On the Windows 11
//! build used for development the newer `IFileDialog` Common Item Dialog blocks
//! before creating a window, so it is not used.
//!
//! Each dialog runs on a dedicated STA thread while the caller waits on a GPUI
//! background task, keeping the UI thread free. On non-Windows targets the
//! functions return `None` until native macOS/Linux pickers are added.

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;

    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
    };
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, GetSaveFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY,
        OFN_NOCHANGEDIR, OFN_NOREADONLYRETURN, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
        OPENFILENAMEW,
    };
    use windows::core::{PCWSTR, PWSTR};

    /// Maximum number of UTF-16 code units in the returned path buffer.
    const PATH_BUFFER_LEN: usize = 32_768;

    const TEXT_FILTER_SPEC: &str = "*.txt;*.md;*.log;*.csv;*.json;*.toml;*.xml;*.yaml;*.yml";
    const ALL_FILES_SPEC: &str = "*.*";

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Builds the double-NUL-terminated filter block used by common dialogs.
    fn filter_block(pairs: &[(&str, &str)]) -> Vec<u16> {
        let mut block = Vec::new();
        for (label, spec) in pairs {
            block.extend(label.encode_utf16());
            block.push(0);
            block.extend(spec.encode_utf16());
            block.push(0);
        }
        block.push(0);
        block
    }

    /// Reads the selected path from a UTF-16, NUL-terminated dialog buffer.
    fn path_from_buffer(buffer: &[u16]) -> Option<PathBuf> {
        let end = buffer.iter().position(|&unit| unit == 0)?;
        if end == 0 {
            return None;
        }
        Some(PathBuf::from(std::ffi::OsString::from_wide(&buffer[..end])))
    }

    fn fill_buffer(buffer: &mut [u16], initial: &str) {
        buffer.fill(0);
        for (slot, unit) in buffer.iter_mut().zip(initial.encode_utf16()) {
            *slot = unit;
        }
        if let Some(last) = buffer.last_mut() {
            *last = 0;
        }
    }

    fn hwnd(owner: Option<isize>) -> HWND {
        owner.map_or_else(HWND::default, |raw| HWND(raw as *mut c_void))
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

    fn initial_dir_wide(start_dir: Option<&std::path::Path>) -> Vec<u16> {
        match start_dir.filter(|path| path.is_dir()) {
            Some(dir) => wide(&dir.to_string_lossy()),
            None => Vec::new(),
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
        let filters = filter_block(&[
            (&text_filter_label, TEXT_FILTER_SPEC),
            (&all_files_label, ALL_FILES_SPEC),
        ]);
        let title = wide(&title);
        let initial_dir = initial_dir_wide(start_dir.as_deref());
        let mut buffer = vec![0u16; PATH_BUFFER_LEN];
        fill_buffer(&mut buffer, "");

        let mut options = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: hwnd(owner),
            lpstrFilter: PCWSTR(filters.as_ptr()),
            nFilterIndex: 1,
            lpstrFile: PWSTR(buffer.as_mut_ptr()),
            nMaxFile: buffer.len() as u32,
            lpstrTitle: PCWSTR(title.as_ptr()),
            Flags: OFN_EXPLORER
                | OFN_FILEMUSTEXIST
                | OFN_PATHMUSTEXIST
                | OFN_NOCHANGEDIR
                | OFN_HIDEREADONLY,
            ..Default::default()
        };
        if !initial_dir.is_empty() {
            options.lpstrInitialDir = PCWSTR(initial_dir.as_ptr());
        }

        // SAFETY: Every pointer in `options` refers to a local buffer that
        // lives for the whole call. The dialog writes at most `nMaxFile` UTF-16
        // units into `buffer`. A FALSE return means the user cancelled or the
        // dialog could not open; either way there is no selected path.
        let accepted = unsafe { GetOpenFileNameW(&mut options).as_bool() };
        if !accepted {
            return None;
        }
        path_from_buffer(&buffer)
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
        // A single "All files" filter keeps every text extension valid; the
        // suggested name already carries .txt for new documents. No default
        // extension is forced, so an explicitly chosen extension is kept.
        let filters = filter_block(&[(&all_files_label, ALL_FILES_SPEC)]);
        let title = wide(&title);
        let initial_dir = initial_dir_wide(start_dir.as_deref());
        let mut buffer = vec![0u16; PATH_BUFFER_LEN];
        fill_buffer(&mut buffer, &suggested_name);

        let mut options = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: hwnd(owner),
            lpstrFilter: PCWSTR(filters.as_ptr()),
            nFilterIndex: 1,
            lpstrFile: PWSTR(buffer.as_mut_ptr()),
            nMaxFile: buffer.len() as u32,
            lpstrTitle: PCWSTR(title.as_ptr()),
            Flags: OFN_EXPLORER
                | OFN_OVERWRITEPROMPT
                | OFN_PATHMUSTEXIST
                | OFN_NOCHANGEDIR
                | OFN_HIDEREADONLY
                | OFN_NOREADONLYRETURN,
            ..Default::default()
        };
        if !initial_dir.is_empty() {
            options.lpstrInitialDir = PCWSTR(initial_dir.as_ptr());
        }

        // SAFETY: Every pointer in `options` refers to a local buffer that
        // lives for the whole call. OFN_OVERWRITEPROMPT makes Windows confirm
        // before returning the name of an existing file. A FALSE return means
        // the user cancelled or the dialog could not open.
        let accepted = unsafe { GetSaveFileNameW(&mut options).as_bool() };
        if !accepted {
            return None;
        }
        path_from_buffer(&buffer)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn filter_block_has_two_nul_terminated_pairs_and_a_final_nul() {
            let block = filter_block(&[("Text", "*.txt"), ("All", "*.*")]);
            let parts: Vec<&[u16]> = block.split(|&unit| unit == 0).collect();
            assert_eq!(parts.len(), 6, "two pairs plus the final empty segment");
            assert_eq!(parts[0], "Text".encode_utf16().collect::<Vec<_>>());
            assert_eq!(parts[1], "*.txt".encode_utf16().collect::<Vec<_>>());
            assert_eq!(parts[2], "All".encode_utf16().collect::<Vec<_>>());
            assert_eq!(parts[3], "*.*".encode_utf16().collect::<Vec<_>>());
            assert!(parts[4].is_empty());
            assert!(parts[5].is_empty());
        }

        #[test]
        fn path_from_buffer_reads_unicode_paths_up_to_the_first_nul() {
            let mut buffer = vec![0u16; 32];
            let text = "C:\\Заметки\\файл с пробелами.txt";
            for (slot, unit) in buffer.iter_mut().zip(text.encode_utf16()) {
                *slot = unit;
            }
            assert_eq!(path_from_buffer(&buffer), Some(PathBuf::from(text)));
        }

        #[test]
        fn an_empty_buffer_is_treated_as_no_selection() {
            assert_eq!(path_from_buffer(&[0, 0, 0]), None);
            assert_eq!(path_from_buffer(&[]), None);
        }

        #[test]
        fn filling_a_buffer_terminates_long_names() {
            let mut buffer = vec![0xAAAAu16; 8];
            fill_buffer(&mut buffer, "abcdefghijklmnop");
            assert_eq!(buffer[7], 0);
            assert_eq!(path_from_buffer(&buffer), Some(PathBuf::from("abcdefg")));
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
    use std::ffi::c_void;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Documents, KF_FLAG_DEFAULT, SHGetKnownFolderPath};

    // SAFETY: SHGetKnownFolderPath returns a COM-allocated UTF-16 string that
    // is copied immediately and then released with CoTaskMemFree.
    let documents = unsafe {
        SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None)
            .ok()
            .and_then(|name| {
                let converted = name.to_string();
                CoTaskMemFree(Some(name.0 as *const c_void));
                converted.ok()
            })
    };
    documents
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_dir())
        .or_else(|| {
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
