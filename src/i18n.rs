//! Interface localization.
//!
//! Every user-visible string lives here. English is the reliable fallback for
//! unknown language codes; Russian and Korean are provided as first-class
//! translations.
//! Document contents are never translated or passed through this module.

use crate::file_io::{MAX_FILE_SIZE_LABEL, ReadFileError, SaveError};

/// A supported interface language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    /// English (also the fallback).
    En,
    /// Russian.
    Ru,
    /// Korean.
    Ko,
}

impl Language {
    /// Canonical locale code used by the editor component's bundled catalog.
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
            Self::Ko => "ko",
        }
    }

    /// Parses a language code (`ru`, `ru-RU`, `en`, `en-US`, `ko`, `ko-KR`, ...).
    /// Returns `None` for codes this build does not translate, so callers
    /// fall back to English.
    pub fn from_code(code: &str) -> Option<Self> {
        let primary = code
            .trim()
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        match primary.as_str() {
            "en" => Some(Self::En),
            "ru" => Some(Self::Ru),
            "ko" => Some(Self::Ko),
            _ => None,
        }
    }
}

/// The language Windows' interface is using, where it can be read.
pub fn system_language() -> Language {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::GetUserDefaultUILanguage;
        // SAFETY: `GetUserDefaultUILanguage` takes no arguments, touches no
        // caller-owned memory, and always returns a language identifier.
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        language_from_windows_langid(lang_id)
    }
    #[cfg(not(windows))]
    {
        let locale = std::env::var("LANG")
            .or_else(|_| std::env::var("LC_ALL"))
            .unwrap_or_default();
        Language::from_code(&locale).unwrap_or(Language::En)
    }
}

// Windows LANGID: the lower ten bits encode the primary language.
#[cfg(any(windows, test))]
fn language_from_windows_langid(lang_id: u16) -> Language {
    match lang_id & 0x03ff {
        0x19 => Language::Ru,
        0x12 => Language::Ko,
        _ => Language::En,
    }
}

/// Resolves a requested language (`None` or `"system"` follows the system;
/// unknown codes fall back to English).
pub fn resolve_language(requested: Option<&str>, system: Language) -> Language {
    match requested.map(str::trim) {
        None => system,
        Some(code) if code.is_empty() || code.eq_ignore_ascii_case("system") => system,
        Some(code) => Language::from_code(code).unwrap_or(Language::En),
    }
}

/// Identifiers for fixed interface strings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// File menu title.
    MenuFile,
    /// Edit menu title.
    MenuEdit,
    /// View menu title.
    MenuView,
    /// Settings menu title.
    MenuSettings,
    /// New document menu item.
    ItemNew,
    /// Open menu item.
    ItemOpen,
    /// Save menu item.
    ItemSave,
    /// Save As menu item.
    ItemSaveAs,
    /// Exit menu item.
    ItemExit,
    /// Undo menu item.
    ItemUndo,
    /// Redo menu item.
    ItemRedo,
    /// Cut menu item.
    ItemCut,
    /// Copy menu item.
    ItemCopy,
    /// Paste menu item.
    ItemPaste,
    /// Select all menu item.
    ItemSelectAll,
    /// Word wrap menu item.
    ItemWordWrap,
    /// About menu item.
    ItemAbout,
    /// Appearance section header.
    SettingsAppearance,
    /// Follow RustyFiles appearance option.
    SettingsFollow,
    /// Local theme section header.
    SettingsLocalTheme,
    /// System theme.
    ThemeSystem,
    /// Light theme.
    ThemeLight,
    /// Dark theme.
    ThemeDark,
    /// Black theme.
    ThemeBlack,
    /// Untitled document name.
    Untitled,
    /// Status bar text for an unsaved document without a path.
    NewDocument,
    /// Status bar clean state.
    StateClean,
    /// Status bar modified state.
    StateModified,
    /// Status bar saved state.
    StateSaved,
    /// Cancel button.
    ButtonCancel,
    /// Don't Save button.
    ButtonDontSave,
    /// Save button.
    ButtonSave,
    /// Reload from Disk button.
    ButtonReload,
    /// Overwrite Anyway button.
    ButtonOverwriteAnyway,
    /// Save Again button.
    ButtonSaveAgain,
    /// Overwrite button.
    ButtonOverwrite,
    /// OK button.
    ButtonOk,
    /// Close button.
    ButtonClose,
    /// Restore button.
    ButtonRestore,
    /// Discard button.
    ButtonDiscard,
    /// Not Now button.
    ButtonNotNow,
    /// About slogan.
    AboutSlogan,
    /// About body text.
    AboutBody,
    /// Recovery dialog title.
    RecoveryTitle,
    /// Recovery dialog message before the path note.
    RecoveryMessage,
    /// Recovery dialog path note (original file).
    RecoveryPath,
    /// Recovery dialog path note (unsaved document).
    RecoveryNoPath,
    /// Status bar warning when a recovery snapshot could not be written.
    RecoveryStatusFailed,
    /// Status bar warning when an old recovery snapshot could not be removed.
    RecoveryCleanupFailed,
    /// Recovery dialog error when a new snapshot could not be written.
    RecoveryRestoreFailed,
    /// Recovery dialog error when a snapshot could not be deleted.
    RecoveryDiscardFailed,
    /// Extra warning shown in the unsaved prompt when recovery failed.
    RecoveryCloseWarning,
    /// Couldn't open file title.
    ErrorOpenTitle,
    /// Couldn't save file title.
    ErrorSaveTitle,
    /// Couldn't reload file title.
    ErrorReloadTitle,
    /// File dialog failure title.
    FileDialogErrorTitle,
    /// File dialog failure message.
    FileDialogErrorMessage,
    /// Unsaved dialog body.
    UnsavedMessage,
    /// Modified externally conflict title.
    ConflictModifiedTitle,
    /// Deleted externally conflict title.
    ConflictDeletedTitle,
    /// Appeared conflict title.
    ConflictAppearedTitle,
    /// Retargeted symbolic link conflict title.
    ConflictRetargetedTitle,
    /// Native Open dialog title.
    DialogOpenTitle,
    /// Native Save As dialog title.
    DialogSaveAsTitle,
    /// Native Open dialog text-file filter label.
    FilterTextFiles,
    /// Native file dialog all-files filter label.
    FilterAllFiles,
}

impl Key {
    /// Every fixed key; used by tests to check every translation exists.
    pub const ALL: &'static [Key] = &[
        Key::MenuFile,
        Key::MenuEdit,
        Key::MenuView,
        Key::MenuSettings,
        Key::ItemNew,
        Key::ItemOpen,
        Key::ItemSave,
        Key::ItemSaveAs,
        Key::ItemExit,
        Key::ItemUndo,
        Key::ItemRedo,
        Key::ItemCut,
        Key::ItemCopy,
        Key::ItemPaste,
        Key::ItemSelectAll,
        Key::ItemWordWrap,
        Key::ItemAbout,
        Key::SettingsAppearance,
        Key::SettingsFollow,
        Key::SettingsLocalTheme,
        Key::ThemeSystem,
        Key::ThemeLight,
        Key::ThemeDark,
        Key::ThemeBlack,
        Key::Untitled,
        Key::NewDocument,
        Key::StateClean,
        Key::StateModified,
        Key::StateSaved,
        Key::ButtonCancel,
        Key::ButtonDontSave,
        Key::ButtonSave,
        Key::ButtonReload,
        Key::ButtonOverwriteAnyway,
        Key::ButtonSaveAgain,
        Key::ButtonOverwrite,
        Key::ButtonOk,
        Key::ButtonClose,
        Key::ButtonRestore,
        Key::ButtonDiscard,
        Key::ButtonNotNow,
        Key::AboutSlogan,
        Key::AboutBody,
        Key::RecoveryTitle,
        Key::RecoveryMessage,
        Key::RecoveryPath,
        Key::RecoveryNoPath,
        Key::RecoveryStatusFailed,
        Key::RecoveryCleanupFailed,
        Key::RecoveryRestoreFailed,
        Key::RecoveryDiscardFailed,
        Key::RecoveryCloseWarning,
        Key::ErrorOpenTitle,
        Key::ErrorSaveTitle,
        Key::ErrorReloadTitle,
        Key::FileDialogErrorTitle,
        Key::FileDialogErrorMessage,
        Key::UnsavedMessage,
        Key::ConflictModifiedTitle,
        Key::ConflictDeletedTitle,
        Key::ConflictAppearedTitle,
        Key::ConflictRetargetedTitle,
        Key::DialogOpenTitle,
        Key::DialogSaveAsTitle,
        Key::FilterTextFiles,
        Key::FilterAllFiles,
    ];
}

/// Returns a fixed interface string in `language`.
pub fn text(language: Language, key: Key) -> &'static str {
    use Key::*;
    use Language::{En, Ko, Ru};
    match (language, key) {
        (En, MenuFile) => "File",
        (Ru, MenuFile) => "Файл",
        (Ko, MenuFile) => "파일",
        (En, MenuEdit) => "Edit",
        (Ru, MenuEdit) => "Правка",
        (Ko, MenuEdit) => "편집",
        (En, MenuView) => "View",
        (Ru, MenuView) => "Вид",
        (Ko, MenuView) => "보기",
        (En, MenuSettings) => "Settings",
        (Ru, MenuSettings) => "Настройки",
        (Ko, MenuSettings) => "설정",
        (En, ItemNew) => "New",
        (Ru, ItemNew) => "Создать",
        (Ko, ItemNew) => "새 문서",
        (En, ItemOpen) => "Open…",
        (Ru, ItemOpen) => "Открыть…",
        (Ko, ItemOpen) => "열기…",
        (En, ItemSave) => "Save",
        (Ru, ItemSave) => "Сохранить",
        (Ko, ItemSave) => "저장",
        (En, ItemSaveAs) => "Save As…",
        (Ru, ItemSaveAs) => "Сохранить как…",
        (Ko, ItemSaveAs) => "다른 이름으로 저장…",
        (En, ItemExit) => "Exit",
        (Ru, ItemExit) => "Выход",
        (Ko, ItemExit) => "종료",
        (En, ItemUndo) => "Undo",
        (Ru, ItemUndo) => "Отменить",
        (Ko, ItemUndo) => "실행 취소",
        (En, ItemRedo) => "Redo",
        (Ru, ItemRedo) => "Повторить",
        (Ko, ItemRedo) => "다시 실행",
        (En, ItemCut) => "Cut",
        (Ru, ItemCut) => "Вырезать",
        (Ko, ItemCut) => "잘라내기",
        (En, ItemCopy) => "Copy",
        (Ru, ItemCopy) => "Копировать",
        (Ko, ItemCopy) => "복사",
        (En, ItemPaste) => "Paste",
        (Ru, ItemPaste) => "Вставить",
        (Ko, ItemPaste) => "붙여넣기",
        (En, ItemSelectAll) => "Select All",
        (Ru, ItemSelectAll) => "Выделить всё",
        (Ko, ItemSelectAll) => "모두 선택",
        (En, ItemWordWrap) => "Word Wrap",
        (Ru, ItemWordWrap) => "Перенос по словам",
        (Ko, ItemWordWrap) => "자동 줄 바꿈",
        (En, ItemAbout) => "About rustypad",
        (Ru, ItemAbout) => "О программе rustypad",
        (Ko, ItemAbout) => "rustypad 정보",
        (En, SettingsAppearance) => "Appearance",
        (Ru, SettingsAppearance) => "Оформление",
        (Ko, SettingsAppearance) => "모양",
        (En, SettingsFollow) => "Follow RustyFiles",
        (Ru, SettingsFollow) => "Следовать за RustyFiles",
        (Ko, SettingsFollow) => "RustyFiles 설정 따르기",
        (En, SettingsLocalTheme) => "Local theme",
        (Ru, SettingsLocalTheme) => "Локальная тема",
        (Ko, SettingsLocalTheme) => "로컬 테마",
        (En, ThemeSystem) => "System",
        (Ru, ThemeSystem) => "Системная",
        (Ko, ThemeSystem) => "시스템",
        (En, ThemeLight) => "Light",
        (Ru, ThemeLight) => "Светлая",
        (Ko, ThemeLight) => "밝게",
        (En, ThemeDark) => "Dark",
        (Ru, ThemeDark) => "Тёмная",
        (Ko, ThemeDark) => "어둡게",
        (En, ThemeBlack) => "Black",
        (Ru, ThemeBlack) => "Чёрная",
        (Ko, ThemeBlack) => "검정",
        (En, Untitled) => "Untitled",
        (Ru, Untitled) => "Без имени",
        (Ko, Untitled) => "제목 없음",
        (En, NewDocument) => "New document",
        (Ru, NewDocument) => "Новый документ",
        (Ko, NewDocument) => "새 문서",
        (En, StateClean) => "Clean",
        (Ru, StateClean) => "Без изменений",
        (Ko, StateClean) => "변경 사항 없음",
        (En, StateModified) => "Modified",
        (Ru, StateModified) => "Изменён",
        (Ko, StateModified) => "수정됨",
        (En, StateSaved) => "Saved",
        (Ru, StateSaved) => "Сохранён",
        (Ko, StateSaved) => "저장됨",
        (En, ButtonCancel) => "Cancel",
        (Ru, ButtonCancel) => "Отмена",
        (Ko, ButtonCancel) => "취소",
        (En, ButtonDontSave) => "Don't Save",
        (Ru, ButtonDontSave) => "Не сохранять",
        (Ko, ButtonDontSave) => "저장 안 함",
        (En, ButtonSave) => "Save",
        (Ru, ButtonSave) => "Сохранить",
        (Ko, ButtonSave) => "저장",
        (En, ButtonReload) => "Reload from Disk",
        (Ru, ButtonReload) => "Загрузить с диска",
        (Ko, ButtonReload) => "디스크에서 다시 불러오기",
        (En, ButtonOverwriteAnyway) => "Overwrite Anyway",
        (Ru, ButtonOverwriteAnyway) => "Всё равно перезаписать",
        (Ko, ButtonOverwriteAnyway) => "그래도 덮어쓰기",
        (En, ButtonSaveAgain) => "Save Again",
        (Ru, ButtonSaveAgain) => "Сохранить снова",
        (Ko, ButtonSaveAgain) => "다시 저장",
        (En, ButtonOverwrite) => "Overwrite",
        (Ru, ButtonOverwrite) => "Перезаписать",
        (Ko, ButtonOverwrite) => "덮어쓰기",
        (En, ButtonOk) => "OK",
        (Ru, ButtonOk) => "ОК",
        (Ko, ButtonOk) => "확인",
        (En, ButtonClose) => "Close",
        (Ru, ButtonClose) => "Закрыть",
        (Ko, ButtonClose) => "닫기",
        (En, ButtonRestore) => "Restore",
        (Ru, ButtonRestore) => "Восстановить",
        (Ko, ButtonRestore) => "복구",
        (En, ButtonDiscard) => "Discard",
        (Ru, ButtonDiscard) => "Удалить",
        (Ko, ButtonDiscard) => "버리기",
        (En, ButtonNotNow) => "Not Now",
        (Ru, ButtonNotNow) => "Не сейчас",
        (Ko, ButtonNotNow) => "나중에",
        (En, AboutSlogan) => "Lightweight. Native. Simple.",
        (Ru, AboutSlogan) => "Лёгкий. Нативный. Простой.",
        (Ko, AboutSlogan) => "가볍고 간결한 네이티브 편집기.",
        (En, AboutBody) => {
            "A focused plain-text editor for Windows, designed to fit into the RustyFiles desktop ecosystem.\n\nMIT License. No telemetry, no ads, and no account required. Your documents stay on your computer."
        }
        (Ru, AboutBody) => {
            "Лёгкий текстовый редактор для Windows, созданный для экосистемы RustyFiles.\n\nЛицензия MIT. Без телеметрии, рекламы и учётных записей. Ваши документы остаются на вашем компьютере."
        }
        (Ko, AboutBody) => {
            "RustyFiles 데스크톱 생태계와 어울리도록 설계된 Windows용 간결한 일반 텍스트 편집기입니다.\n\nMIT 라이선스. 사용 정보 수집과 광고가 없으며 계정도 필요하지 않습니다. 문서는 내 컴퓨터에만 보관됩니다."
        }
        (En, RecoveryTitle) => "Unsaved text recovered",
        (Ru, RecoveryTitle) => "Найден несохранённый текст",
        (Ko, RecoveryTitle) => "저장하지 않은 텍스트 복구",
        (En, RecoveryMessage) => {
            "rustypad closed before saving a document. Its text was kept locally and can be restored as a new document."
        }
        (Ru, RecoveryMessage) => {
            "rustypad завершился, не сохранив документ. Текст был сохранён локально и может быть восстановлен как новый документ."
        }
        (Ko, RecoveryMessage) => {
            "문서를 저장하기 전에 rustypad가 종료되었습니다. 로컬에 보관된 텍스트를 새 문서로 복구할 수 있습니다."
        }
        (En, RecoveryPath) => "Original file:",
        (Ru, RecoveryPath) => "Исходный файл:",
        (Ko, RecoveryPath) => "원본 파일:",
        (En, RecoveryNoPath) => "The document had not been saved to a file yet.",
        (Ru, RecoveryNoPath) => "Документ ещё не был сохранён в файл.",
        (Ko, RecoveryNoPath) => "아직 문서를 파일로 저장하지 않았습니다.",
        (En, RecoveryStatusFailed) => "Recovery copy not saved",
        (Ru, RecoveryStatusFailed) => "Копия не сохранена",
        (Ko, RecoveryStatusFailed) => "복구 사본을 저장하지 못함",
        (En, RecoveryCleanupFailed) => "Old recovery copy not removed",
        (Ru, RecoveryCleanupFailed) => "Старая копия не удалена",
        (Ko, RecoveryCleanupFailed) => "이전 복구 사본을 제거하지 못함",
        (En, RecoveryRestoreFailed) => {
            "rustypad couldn't save a new recovery copy, so the recovered text was not loaded. Your text was not changed. Check free disk space and folder permissions, then choose Restore again."
        }
        (Ru, RecoveryRestoreFailed) => {
            "rustypad не смог сохранить новую резервную копию, поэтому восстановленный текст не загружен. Текст не изменён. Проверьте свободное место и права на папку и снова нажмите «Восстановить»."
        }
        (Ko, RecoveryRestoreFailed) => {
            "새 복구 사본을 저장하지 못해 복구된 텍스트를 불러오지 않았습니다. 텍스트는 변경되지 않았습니다. 디스크 여유 공간과 폴더 권한을 확인한 다음 다시 복구를 선택하세요."
        }
        (En, RecoveryDiscardFailed) => {
            "rustypad couldn't delete the recovery file. Check folder permissions and try again."
        }
        (Ru, RecoveryDiscardFailed) => {
            "rustypad не смог удалить файл восстановления. Проверьте права на папку и повторите."
        }
        (Ko, RecoveryDiscardFailed) => {
            "복구 파일을 삭제하지 못했습니다. 폴더 권한을 확인하고 다시 시도하세요."
        }
        (En, RecoveryCloseWarning) => {
            "Warning: the latest changes could not be copied to the local recovery folder. If rustypad closes or its process ends now, those changes may be lost."
        }
        (Ru, RecoveryCloseWarning) => {
            "Внимание: последние изменения не удалось записать в локальную папку восстановления. Если сейчас закрыть rustypad или завершить его процесс, эти изменения могут быть потеряны."
        }
        (Ko, RecoveryCloseWarning) => {
            "경고: 최신 변경 사항을 로컬 복구 폴더에 복사하지 못했습니다. 지금 rustypad를 닫거나 프로세스를 종료하면 해당 변경 사항을 잃을 수 있습니다."
        }
        (En, ErrorOpenTitle) => "Couldn't open file",
        (Ru, ErrorOpenTitle) => "Не удалось открыть файл",
        (Ko, ErrorOpenTitle) => "파일을 열 수 없음",
        (En, ErrorSaveTitle) => "Couldn't save file",
        (Ru, ErrorSaveTitle) => "Не удалось сохранить файл",
        (Ko, ErrorSaveTitle) => "파일을 저장할 수 없음",
        (En, ErrorReloadTitle) => "Couldn't reload file",
        (Ru, ErrorReloadTitle) => "Не удалось загрузить файл",
        (Ko, ErrorReloadTitle) => "파일을 다시 불러올 수 없음",
        (En, FileDialogErrorTitle) => "File dialog could not be opened",
        (Ru, FileDialogErrorTitle) => "Не удалось открыть диалог выбора файла",
        (Ko, FileDialogErrorTitle) => "파일 대화 상자를 열 수 없음",
        (En, FileDialogErrorMessage) => {
            "rustypad couldn't open the system file dialog. Nothing was opened or saved, and your document is unchanged. Try again."
        }
        (Ru, FileDialogErrorMessage) => {
            "rustypad не смог открыть системный диалог выбора файла. Ничего не было открыто или сохранено, документ не изменён. Попробуйте снова."
        }
        (Ko, FileDialogErrorMessage) => {
            "rustypad가 시스템 파일 대화 상자를 열지 못했습니다. 아무 파일도 열거나 저장하지 않았으며 문서는 변경되지 않았습니다. 다시 시도하세요."
        }
        (En, UnsavedMessage) => "Your changes will be lost if you don't save them.",
        (Ru, UnsavedMessage) => "Если не сохранить изменения, они будут потеряны.",
        (Ko, UnsavedMessage) => "저장하지 않으면 변경 사항을 잃게 됩니다.",
        (En, ConflictModifiedTitle) => "File changed on disk",
        (Ru, ConflictModifiedTitle) => "Файл изменён на диске",
        (Ko, ConflictModifiedTitle) => "디스크의 파일이 변경됨",
        (En, ConflictDeletedTitle) => "File no longer exists",
        (Ru, ConflictDeletedTitle) => "Файла больше нет",
        (Ko, ConflictDeletedTitle) => "파일이 더 이상 존재하지 않음",
        (En, ConflictAppearedTitle) => "File already exists",
        (Ru, ConflictAppearedTitle) => "Файл уже существует",
        (Ko, ConflictAppearedTitle) => "파일이 이미 존재함",
        (En, ConflictRetargetedTitle) => "Link points to a different file",
        (Ru, ConflictRetargetedTitle) => "Ссылка указывает на другой файл",
        (Ko, ConflictRetargetedTitle) => "링크가 다른 파일을 가리킴",
        (En, DialogOpenTitle) => "Open",
        (Ru, DialogOpenTitle) => "Открыть",
        (Ko, DialogOpenTitle) => "열기",
        (En, DialogSaveAsTitle) => "Save As",
        (Ru, DialogSaveAsTitle) => "Сохранить как",
        (Ko, DialogSaveAsTitle) => "다른 이름으로 저장",
        (En, FilterTextFiles) => {
            "Text files (*.txt; *.md; *.log; *.csv; *.json; *.toml; *.xml; *.yaml; *.yml)"
        }
        (Ru, FilterTextFiles) => {
            "Текстовые файлы (*.txt; *.md; *.log; *.csv; *.json; *.toml; *.xml; *.yaml; *.yml)"
        }
        (Ko, FilterTextFiles) => {
            "텍스트 파일 (*.txt; *.md; *.log; *.csv; *.json; *.toml; *.xml; *.yaml; *.yml)"
        }
        (En, FilterAllFiles) => "All files (*.*)",
        (Ru, FilterAllFiles) => "Все файлы (*.*)",
        (Ko, FilterAllFiles) => "모든 파일 (*.*)",
    }
}

/// Unsaved-changes dialog title with the document name.
pub fn unsaved_title(language: Language, name: &str) -> String {
    match language {
        Language::En => format!("Save changes to \"{name}\"?"),
        Language::Ru => format!("Сохранить изменения в «{name}»?"),
        Language::Ko => format!("\"{name}\"의 변경 사항을 저장하시겠습니까?"),
    }
}

/// Modified-externally conflict message.
pub fn conflict_modified_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" was modified outside rustypad since you opened or last saved it.\n\nrustypad did not overwrite the newer version. Reload from Disk discards your edits here; Overwrite Anyway replaces the disk file with your version."
        ),
        Language::Ru => format!(
            "Файл «{name}» был изменён вне rustypad после открытия или последнего сохранения.\n\nrustypad не стал перезаписывать новую версию. «Загрузить с диска» отменит ваши правки здесь; «Всё равно перезаписать» заменит файл на диске вашей версией."
        ),
        Language::Ko => format!(
            "\"{name}\" 파일을 열거나 마지막으로 저장한 이후 rustypad 외부에서 파일이 변경되었습니다.\n\nrustypad는 새 버전을 덮어쓰지 않았습니다. 디스크에서 다시 불러오기를 선택하면 현재 편집 내용이 사라지며, 그래도 덮어쓰기를 선택하면 디스크의 파일을 현재 문서로 바꿉니다."
        ),
    }
}

/// Deleted-externally conflict message.
pub fn conflict_deleted_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" was moved or deleted outside rustypad.\n\nChoose Save Again to recreate it at the same path, or Cancel to keep your document open without saving."
        ),
        Language::Ru => format!(
            "Файл «{name}» был перемещён или удалён вне rustypad.\n\nВыберите «Сохранить снова», чтобы создать его по тому же пути, или «Отмена», чтобы оставить документ открытым без сохранения."
        ),
        Language::Ko => format!(
            "\"{name}\" 파일이 rustypad 외부에서 이동되거나 삭제되었습니다.\n\n다시 저장을 선택하면 같은 경로에 파일을 다시 만들며, 취소를 선택하면 저장하지 않고 문서를 열린 상태로 유지합니다."
        ),
    }
}

/// Appeared-at-path conflict message.
pub fn conflict_appeared_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" already exists at this location.\n\nrustypad did not overwrite it. Choose Overwrite to replace it, or Cancel to keep both files."
        ),
        Language::Ru => format!(
            "Файл «{name}» уже существует в этой папке.\n\nrustypad не стал его перезаписывать. Выберите «Перезаписать», чтобы заменить его, или «Отмена», чтобы сохранить оба файла."
        ),
        Language::Ko => format!(
            "이 위치에 \"{name}\" 파일이 이미 존재합니다.\n\nrustypad는 파일을 덮어쓰지 않았습니다. 덮어쓰기를 선택하면 기존 파일을 바꾸며, 취소를 선택하면 두 파일을 모두 유지합니다."
        ),
    }
}

/// Retargeted-symbolic-link conflict message.
pub fn conflict_retargeted_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" is a symbolic link whose target changed outside rustypad since you opened or last saved it.\n\nrustypad did not write to the new target. Reload from Disk loads the current link target and discards your edits here; Cancel keeps your document open so you can use Save As to save it to another file."
        ),
        Language::Ru => format!(
            "Файл «{name}» — это символическая ссылка, цель которой изменилась вне rustypad после открытия или последнего сохранения.\n\nrustypad не стал записывать данные в новую цель. «Загрузить с диска» загрузит текущую цель ссылки и отменит ваши правки здесь; «Отмена» оставит документ открытым, чтобы вы могли сохранить его в другой файл через «Сохранить как»."
        ),
        Language::Ko => format!(
            "\"{name}\"은 문서를 열거나 마지막으로 저장한 이후 rustypad 외부에서 대상이 변경된 심볼릭 링크입니다.\n\nrustypad는 새 대상에 내용을 쓰지 않았습니다. 디스크에서 다시 불러오기를 선택하면 현재 링크 대상을 불러오고 편집 내용을 버립니다. 취소를 선택하면 문서를 계속 열어 두고 다른 이름으로 저장을 사용해 다른 파일에 저장할 수 있습니다."
        ),
    }
}

/// Save As error message when the chosen destination link was retargeted while
/// rustypad was preparing to save. Reloading that link would replace the
/// current document, so no reload action is offered.
pub fn save_as_retargeted_message(language: Language, name: &str) -> String {
    match language {
        Language::En => format!(
            "\"{name}\" is a symbolic link whose target changed while rustypad was preparing to save it.\n\nrustypad did not write anything to the new target, and your document is unchanged. The link may have been changed by another program. Choose Save As again to pick another destination."
        ),
        Language::Ru => format!(
            "Файл «{name}» — это символическая ссылка, цель которой изменилась, пока rustypad готовился к сохранению.\n\nrustypad ничего не записал в новую цель, документ не изменён. Возможно, ссылку изменила другая программа. Снова выберите «Сохранить как», чтобы указать другое место."
        ),
        Language::Ko => format!(
            "rustypad가 \"{name}\" 파일을 저장할 준비를 하는 동안 심볼릭 링크의 대상이 변경되었습니다.\n\nrustypad는 새 대상에 아무 내용도 쓰지 않았으며 문서는 변경되지 않았습니다. 다른 프로그램이 링크를 변경했을 수 있습니다. 다른 이름으로 저장을 다시 선택해 다른 저장 위치를 지정하세요."
        ),
    }
}

/// Recovery dialog message.
pub fn recovery_message(language: Language, original_path: Option<&str>) -> String {
    let mut message = text(language, Key::RecoveryMessage).to_string();
    message.push_str("\n\n");
    match original_path {
        Some(path) => {
            message.push_str(text(language, Key::RecoveryPath));
            message.push(' ');
            message.push_str(path);
        }
        None => message.push_str(text(language, Key::RecoveryNoPath)),
    }
    message
}

/// Unsaved-changes dialog message, with an extra warning when the latest
/// changes could not be copied to the local recovery folder.
pub fn unsaved_message(language: Language, recovery_failed: bool) -> String {
    let mut message = text(language, Key::UnsavedMessage).to_string();
    if recovery_failed {
        message.push_str("\n\n");
        message.push_str(text(language, Key::RecoveryCloseWarning));
    }
    message
}

/// Status bar cursor position.
pub fn cursor_label(language: Language, line: usize, column: usize) -> String {
    match language {
        Language::En => format!("Ln {line}, Col {column}"),
        Language::Ru => format!("Стр. {line}, стлб. {column}"),
        Language::Ko => format!("줄 {line}, 열 {column}"),
    }
}

/// Localized explanation for a file-open error.
pub fn read_error_message(language: Language, error: &ReadFileError) -> String {
    match language {
        Language::En => error.user_message(),
        Language::Ru => match error {
            ReadFileError::NotFound(path) => format!(
                "Файл не найден.\n\n{}\n\nВозможно, он был перемещён, переименован или удалён.",
                path.display()
            ),
            ReadFileError::PermissionDenied(path) => format!(
                "У rustypad нет разрешения открыть этот файл.\n\n{}\n\nПроверьте права на файл или выберите другой файл.",
                path.display()
            ),
            ReadFileError::IsDirectory(path) => {
                format!("Это папка, а не текстовый файл.\n\n{}", path.display())
            }
            ReadFileError::SymlinkLoop(path) => format!(
                "Этот путь — символическая ссылка, которая указывает сама на себя или образует цикл.\n\n{}\n\nrustypad не стал открывать файл и не трогал ни ссылку, ни её цели. Исправьте или удалите ссылку в Проводнике и попробуйте снова.",
                path.display()
            ),
            ReadFileError::TooLarge { path, size } => format!(
                "Файл слишком большой, чтобы открыть его безопасно.\n\n{}\n\nЕго размер — {size} байт; текущий предел — {MAX_FILE_SIZE_LABEL}. Файл не загружался и остался нетронутым.",
                path.display()
            ),
            ReadFileError::Binary(path) => format!(
                "Похоже, это двоичный файл, поэтому rustypad не стал его открывать.\n\n{}\n\nrustypad работает только с простым текстом и не рискует повредить двоичные данные.",
                path.display()
            ),
            ReadFileError::UnsupportedEncoding { path, encoding } => format!(
                "Файл использует кодировку {encoding}, которую rustypad пока не поддерживает.\n\n{}\n\nФайл не открывался и не преобразовывался. Сохраните его как UTF-8 в другой программе и попробуйте снова.",
                path.display()
            ),
            ReadFileError::InvalidUtf8(path) => format!(
                "Файл не является корректным UTF-8 и может использовать другую кодировку.\n\n{}\n\nrustypad не стал его открывать или преобразовывать, поэтому исходный файл не тронут.",
                path.display()
            ),
            ReadFileError::Io { path, message } => format!(
                "Не удалось прочитать файл.\n\n{}\n\n{message}",
                path.display()
            ),
        },
        Language::Ko => match error {
            ReadFileError::NotFound(path) => format!(
                "파일을 찾을 수 없습니다.\n\n{}\n\n파일이 이동되거나 이름이 변경되었거나 삭제되었을 수 있습니다.",
                path.display()
            ),
            ReadFileError::PermissionDenied(path) => format!(
                "rustypad에 이 파일을 열 권한이 없습니다.\n\n{}\n\n파일의 권한을 확인하거나 다른 파일을 선택하세요.",
                path.display()
            ),
            ReadFileError::IsDirectory(path) => format!(
                "이 경로는 텍스트 파일이 아닌 폴더입니다.\n\n{}",
                path.display()
            ),
            ReadFileError::SymlinkLoop(path) => format!(
                "이 경로는 자기 자신을 가리키거나 순환하는 심볼릭 링크입니다.\n\n{}\n\nrustypad는 파일을 열지 않았으며 링크와 그 대상을 변경하지 않았습니다. 파일 탐색기에서 링크를 수정하거나 제거한 후 다시 시도하세요.",
                path.display()
            ),
            ReadFileError::TooLarge { path, size } => format!(
                "이 파일은 안전하게 열기에는 너무 큽니다.\n\n{}\n\n파일 크기는 {size}바이트이며 현재 제한은 {MAX_FILE_SIZE_LABEL}입니다. 파일을 불러오지 않았으며 변경하지 않았습니다.",
                path.display()
            ),
            ReadFileError::Binary(path) => format!(
                "이 파일은 바이너리 파일로 보이므로 rustypad가 열지 않았습니다.\n\n{}\n\nrustypad는 일반 텍스트만 편집하며 바이너리 데이터가 손상될 위험을 피합니다.",
                path.display()
            ),
            ReadFileError::UnsupportedEncoding { path, encoding } => format!(
                "이 파일은 rustypad에서 아직 지원하지 않는 {encoding} 인코딩을 사용합니다.\n\n{}\n\n파일을 열거나 변환하지 않았습니다. 다른 프로그램에서 UTF-8로 저장한 후 다시 시도하세요.",
                path.display()
            ),
            ReadFileError::InvalidUtf8(path) => format!(
                "이 파일은 올바른 UTF-8 형식이 아니며 다른 인코딩을 사용할 수 있습니다.\n\n{}\n\nrustypad는 파일을 열거나 변환하지 않았으므로 원본 파일은 변경되지 않았습니다.",
                path.display()
            ),
            ReadFileError::Io { path, message } => format!(
                "파일을 읽을 수 없습니다.\n\n{}\n\n{message}",
                path.display()
            ),
        },
    }
}

/// Localized explanation for a save error.
pub fn save_error_message(language: Language, error: &SaveError) -> String {
    match language {
        Language::En => error.user_message(),
        Language::Ru => match error {
            SaveError::Conflict(crate::file_io::ConflictKind::ModifiedExternally) => {
                "Файл изменился на диске после открытия или последнего сохранения.\n\nrustypad остановился до перезаписи. Выберите «Всё равно перезаписать», чтобы заменить новую версию, «Загрузить с диска», чтобы отменить правки в этом окне, или «Отмена».".to_string()
            }
            SaveError::Conflict(crate::file_io::ConflictKind::DeletedExternally) => {
                "Файл был перемещён или удалён вне rustypad.\n\nВыберите «Всё равно перезаписать», чтобы сохранить его снова по этому пути, или «Отмена».".to_string()
            }
            SaveError::Conflict(crate::file_io::ConflictKind::Appeared) => {
                "По этому пути уже существует файл.\n\nrustypad не стал его перезаписывать. Выберите «Всё равно перезаписать», чтобы заменить его, или «Отмена».".to_string()
            }
            SaveError::Conflict(crate::file_io::ConflictKind::Retargeted) => {
                "Символическая ссылка теперь указывает на другой файл, чем при открытии или последнем сохранении этого документа.\n\nrustypad не стал записывать данные в новую цель. «Загрузить с диска» загрузит текущую цель ссылки и отменит ваши правки здесь; «Отмена» оставит документ открытым, чтобы вы могли сохранить его в другой файл через «Сохранить как».".to_string()
            }
            SaveError::IsDirectory(path) => {
                format!("Это папка, а не файл.\n\n{}", path.display())
            }
            SaveError::ReadOnly(path) => format!(
                "Файл доступен только для чтения.\n\n{}\n\nrustypad не стал его изменять. Снимите атрибут «Только чтение» в Проводнике или используйте «Сохранить как», чтобы создать новый файл.",
                path.display()
            ),
            SaveError::PermissionDenied(path) => format!(
                "У rustypad нет разрешения сохранить этот файл.\n\n{}\n\nВозможно, файл открыт в другой программе или папка не разрешает запись. Исходный файл остался нетронутым.",
                path.display()
            ),
            SaveError::ParentMissing(path) => format!(
                "Папка для этого файла не существует.\n\n{}\n\nСначала создайте папку или выберите другое место.",
                path.display()
            ),
            SaveError::SymlinkLoop(path) => format!(
                "Этот путь — символическая ссылка, которая указывает сама на себя или образует цикл.\n\n{}\n\nrustypad не трогал ни ссылку, ни её цели. Исправьте или удалите ссылку в Проводнике и попробуйте снова.",
                path.display()
            ),
            SaveError::ReplaceRemoveFailed { path, temp } => format!(
                "Windows не смог удалить старый файл при его замене (ошибка 1175).\n\n{}\n\nОба файла сохранили свои имена. Новый текст сохранён во временном файле:\n{}\n\nИсходный файл не изменён. Проверьте папку и права на неё, затем попробуйте сохранить снова или используйте «Сохранить как», чтобы записать текст в другое место.",
                path.display(),
                temp.display()
            ),
            SaveError::ReplaceMoveFailed { path, temp } => format!(
                "Windows не смог переместить файл замены на место (ошибка 1176).\n\n{}\n\nНовый текст сохранён во временном файле:\n{}\n\nТак как резервная копия не запрашивалась, исходный файл по пути выше мог исчезнуть или остаться со старым текстом. Проверьте папку перед следующей попыткой или используйте «Сохранить как», чтобы записать текст в другой файл.",
                path.display(),
                temp.display()
            ),
            SaveError::ReplaceIncomplete { path, temp } => format!(
                "Windows не смог завершить замену файла (ошибка 1177).\n\n{}\n\nНовый текст сохранён во временном файле:\n{}\n\nWindows также переименовал исходный файл в этой же папке (новое имя неизвестно). Проверьте папку перед следующей попыткой или используйте «Сохранить как», чтобы записать текст в другой файл.",
                path.display(),
                temp.display()
            ),
            SaveError::Io { path, message } => format!(
                "Не удалось сохранить файл.\n\n{}\n\n{message}",
                path.display()
            ),
        },
        Language::Ko => match error {
            SaveError::Conflict(crate::file_io::ConflictKind::ModifiedExternally) => {
                "문서를 열거나 마지막으로 저장한 이후 디스크의 파일이 변경되었습니다.\n\nrustypad는 덮어쓰기 전에 중지했습니다. 그래도 덮어쓰기를 선택하면 새 버전을 바꾸며, 디스크에서 다시 불러오기를 선택하면 현재 창의 편집 내용을 버립니다. 취소할 수도 있습니다.".to_string()
            }
            SaveError::Conflict(crate::file_io::ConflictKind::DeletedExternally) => {
                "파일이 rustypad 외부에서 이동되거나 삭제되었습니다.\n\n그래도 덮어쓰기를 선택하면 같은 위치에 다시 저장하며, 취소할 수도 있습니다.".to_string()
            }
            SaveError::Conflict(crate::file_io::ConflictKind::Appeared) => {
                "이 위치에 파일이 이미 존재합니다.\n\nrustypad는 파일을 덮어쓰지 않았습니다. 그래도 덮어쓰기를 선택하면 기존 파일을 바꾸며, 취소할 수도 있습니다.".to_string()
            }
            SaveError::Conflict(crate::file_io::ConflictKind::Retargeted) => {
                "심볼릭 링크가 문서를 열거나 마지막으로 저장했을 때와 다른 파일을 가리킵니다.\n\nrustypad는 새 대상에 내용을 쓰지 않았습니다. 디스크에서 다시 불러오기를 선택하면 현재 링크 대상을 불러오고 이 창의 편집 내용을 버립니다. 취소를 선택하면 문서를 계속 열어 두고 다른 이름으로 저장을 사용해 다른 파일에 저장할 수 있습니다.".to_string()
            }
            SaveError::IsDirectory(path) => format!(
                "이 경로는 파일이 아닌 폴더입니다.\n\n{}",
                path.display()
            ),
            SaveError::ReadOnly(path) => format!(
                "이 파일은 읽기 전용입니다.\n\n{}\n\nrustypad는 파일을 변경하지 않았습니다. 파일 탐색기에서 읽기 전용 속성을 해제하거나 다른 이름으로 저장을 사용해 새 파일에 저장하세요.",
                path.display()
            ),
            SaveError::PermissionDenied(path) => format!(
                "rustypad에 이 파일을 저장할 권한이 없습니다.\n\n{}\n\n다른 프로그램에서 파일을 열었거나 폴더에 쓰기 권한이 없을 수 있습니다. 원본 파일은 변경되지 않았습니다.",
                path.display()
            ),
            SaveError::ParentMissing(path) => format!(
                "이 파일을 저장할 폴더가 존재하지 않습니다.\n\n{}\n\n먼저 폴더를 만들거나 다른 위치를 선택하세요.",
                path.display()
            ),
            SaveError::SymlinkLoop(path) => format!(
                "이 경로는 자기 자신을 가리키거나 순환하는 심볼릭 링크입니다.\n\n{}\n\nrustypad는 링크와 그 대상을 변경하지 않았습니다. 파일 탐색기에서 링크를 수정하거나 제거한 후 다시 시도하세요.",
                path.display()
            ),
            SaveError::ReplaceRemoveFailed { path, temp } => format!(
                "Windows가 파일을 바꾸는 중 기존 파일을 제거하지 못했습니다(오류 1175).\n\n{}\n\nWindows는 대상 파일과 교체할 파일의 이름을 그대로 유지했습니다. 새 텍스트는 다음 임시 파일에 보관되었습니다.\n{}\n\n원본 파일은 변경되지 않았습니다. 폴더와 해당 권한을 확인한 후 다시 저장하거나 다른 이름으로 저장을 사용해 다른 위치에 저장하세요.",
                path.display(),
                crate::file_io::display_path(temp)
            ),
            SaveError::ReplaceMoveFailed { path, temp } => format!(
                "Windows가 교체할 파일을 대상 위치로 이동하지 못했습니다(오류 1176).\n\n{}\n\n새 텍스트는 다음 임시 파일에 보관되었습니다.\n{}\n\n백업 파일을 요청하지 않았으므로 위 경로의 원본 파일이 사라졌거나 이전 텍스트가 남아 있을 수 있습니다. 다시 시도하기 전에 폴더를 확인하거나 다른 이름으로 저장을 사용해 다른 파일에 저장하세요.",
                path.display(),
                crate::file_io::display_path(temp)
            ),
            SaveError::ReplaceIncomplete { path, temp } => format!(
                "Windows가 파일 교체를 완료하지 못했습니다(오류 1177).\n\n{}\n\n새 텍스트는 다음 임시 파일에 보관되었습니다.\n{}\n\nWindows는 원본 파일의 이름도 같은 폴더에서 변경했습니다(새 이름은 알 수 없습니다). 다시 시도하기 전에 폴더를 확인하거나 다른 이름으로 저장을 사용해 다른 파일에 저장하세요.",
                path.display(),
                crate::file_io::display_path(temp)
            ),
            SaveError::Io { path, message } => format!(
                "파일을 저장할 수 없습니다.\n\n{}\n\n{message}",
                path.display()
            ),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_io::ConflictKind;

    #[test]
    fn every_fixed_key_has_text_in_all_languages() {
        for &key in Key::ALL {
            for language in [Language::En, Language::Ru, Language::Ko] {
                assert!(
                    !text(language, key).trim().is_empty(),
                    "{language:?} is missing {key:?}"
                );
            }
        }
    }

    #[test]
    fn english_is_the_fallback_for_unknown_languages() {
        let system = Language::Ru;
        assert_eq!(resolve_language(Some("en"), system), Language::En);
        assert_eq!(resolve_language(Some("ru-RU"), system), Language::Ru);
        assert_eq!(resolve_language(Some("ru_RU"), system), Language::Ru);
        assert_eq!(resolve_language(Some("de"), system), Language::En);
        assert_eq!(resolve_language(Some("tr"), system), Language::En);
        assert_eq!(resolve_language(Some("system"), system), Language::Ru);
        assert_eq!(resolve_language(None, system), Language::Ru);
        assert_eq!(resolve_language(Some("  "), Language::En), Language::En);
        assert_eq!(Language::from_code("RU"), Some(Language::Ru));
        assert_eq!(Language::from_code("en-US"), Some(Language::En));
        assert_eq!(Language::from_code("de"), None);
    }

    #[test]
    fn korean_language_codes_and_system_language_are_supported() {
        for code in ["ko", "ko-KR", "ko_KR", " KO-kr "] {
            assert_eq!(Language::from_code(code), Some(Language::Ko));
            assert_eq!(resolve_language(Some(code), Language::En), Language::Ko);
        }
        for language in [Language::En, Language::Ru, Language::Ko] {
            assert_eq!(Language::from_code(language.code()), Some(language));
        }
        assert_eq!(Language::Ko.code(), "ko");
        assert_eq!(language_from_windows_langid(0x0412), Language::Ko);
        assert_eq!(language_from_windows_langid(0x0419), Language::Ru);
        assert_eq!(language_from_windows_langid(0x0409), Language::En);
        assert_eq!(resolve_language(None, Language::Ko), Language::Ko);
        assert_eq!(resolve_language(Some("system"), Language::Ko), Language::Ko);
        assert_eq!(resolve_language(Some("de-DE"), Language::Ko), Language::En);
    }

    fn contains_hangul(text: &str) -> bool {
        text.chars().any(|ch| ('가'..='힣').contains(&ch))
    }

    #[test]
    fn korean_fixed_and_dynamic_text_is_translated() {
        for &key in Key::ALL {
            assert!(contains_hangul(text(Language::Ko, key)), "{key:?}");
        }
        let name = "문서 {name}.txt";
        for message in [
            unsaved_title(Language::Ko, name),
            conflict_modified_message(Language::Ko, name),
            conflict_deleted_message(Language::Ko, name),
            conflict_appeared_message(Language::Ko, name),
            conflict_retargeted_message(Language::Ko, name),
            save_as_retargeted_message(Language::Ko, name),
            recovery_message(Language::Ko, Some(name)),
        ] {
            assert!(message.contains(name));
            assert!(contains_hangul(&message.replace(name, "")));
        }
        assert_eq!(cursor_label(Language::Ko, 3, 7), "줄 3, 열 7");
        assert_eq!(text(Language::Ko, Key::MenuFile), "파일");
        assert!(
            text(Language::Ko, Key::FilterTextFiles)
                .contains("*.txt; *.md; *.log; *.csv; *.json; *.toml; *.xml; *.yaml; *.yml")
        );
        assert!(text(Language::Ko, Key::FilterAllFiles).ends_with("(*.*)"));
        assert!(
            recovery_message(Language::Ko, None).ends_with(text(Language::Ko, Key::RecoveryNoPath))
        );
    }

    #[test]
    fn korean_errors_keep_all_substituted_values_and_safety_warnings() {
        let path = std::path::PathBuf::from(r"C:\Notes\문서 {name}.txt");
        let temp = std::path::PathBuf::from(r"C:\Notes\복구.tmp");
        let detail = "OS error 123";
        let read_errors = [
            ReadFileError::NotFound(path.clone()),
            ReadFileError::PermissionDenied(path.clone()),
            ReadFileError::IsDirectory(path.clone()),
            ReadFileError::SymlinkLoop(path.clone()),
            ReadFileError::TooLarge {
                path: path.clone(),
                size: 17_000_000,
            },
            ReadFileError::Binary(path.clone()),
            ReadFileError::UnsupportedEncoding {
                path: path.clone(),
                encoding: "UTF-16",
            },
            ReadFileError::InvalidUtf8(path.clone()),
            ReadFileError::Io {
                path: path.clone(),
                message: detail.into(),
            },
        ];
        for error in read_errors {
            let message = read_error_message(Language::Ko, &error);
            assert!(contains_hangul(
                &message.replace(path.to_str().unwrap(), "")
            ));
            assert!(message.contains(path.to_str().unwrap()));
            match error {
                ReadFileError::TooLarge { size, .. } => {
                    assert!(message.contains(&size.to_string()));
                    assert!(message.contains(MAX_FILE_SIZE_LABEL));
                }
                ReadFileError::UnsupportedEncoding { encoding, .. } => {
                    assert!(message.contains(encoding))
                }
                ReadFileError::Io { .. } => assert!(message.contains(detail)),
                _ => {}
            }
        }
        let save_errors = [
            SaveError::IsDirectory(path.clone()),
            SaveError::ReadOnly(path.clone()),
            SaveError::PermissionDenied(path.clone()),
            SaveError::ParentMissing(path.clone()),
            SaveError::SymlinkLoop(path.clone()),
            SaveError::ReplaceRemoveFailed {
                path: path.clone(),
                temp: temp.clone(),
            },
            SaveError::ReplaceMoveFailed {
                path: path.clone(),
                temp: temp.clone(),
            },
            SaveError::ReplaceIncomplete {
                path: path.clone(),
                temp: temp.clone(),
            },
            SaveError::Io {
                path: path.clone(),
                message: detail.into(),
            },
        ];
        for error in save_errors {
            let message = save_error_message(Language::Ko, &error);
            let translated = message
                .replace(path.to_str().unwrap(), "")
                .replace(temp.to_str().unwrap(), "");
            assert!(contains_hangul(&translated));
            assert!(message.contains(path.to_str().unwrap()));
            match error {
                SaveError::ReplaceRemoveFailed { .. } => {
                    assert!(message.contains("1175") && message.contains(temp.to_str().unwrap()));
                    assert!(message.contains("원본 파일은 변경되지 않았습니다"));
                }
                SaveError::ReplaceMoveFailed { .. } => {
                    assert!(message.contains("1176") && message.contains(temp.to_str().unwrap()));
                    assert!(message.contains("사라졌거나"));
                }
                SaveError::ReplaceIncomplete { .. } => {
                    assert!(message.contains("1177") && message.contains(temp.to_str().unwrap()));
                    assert!(message.contains("새 이름은 알 수 없습니다"));
                }
                SaveError::Io { .. } => assert!(message.contains(detail)),
                _ => {}
            }
        }
        for kind in [
            ConflictKind::ModifiedExternally,
            ConflictKind::DeletedExternally,
            ConflictKind::Appeared,
            ConflictKind::Retargeted,
        ] {
            let message = save_error_message(Language::Ko, &SaveError::Conflict(kind));
            assert!(contains_hangul(&message));
            assert!(message.contains(text(Language::Ko, Key::ButtonCancel)));
        }
    }

    #[test]
    fn russian_strings_are_actually_translated() {
        assert_eq!(text(Language::Ru, Key::MenuFile), "Файл");
        assert_ne!(
            text(Language::Ru, Key::SettingsFollow),
            text(Language::En, Key::SettingsFollow)
        );
        assert!(unsaved_title(Language::Ru, "a.txt").contains("a.txt"));
        assert!(cursor_label(Language::Ru, 3, 7).contains('3'));
        assert!(cursor_label(Language::En, 3, 7).contains("Ln 3"));
    }

    #[test]
    fn unsaved_message_adds_recovery_warning_only_when_needed() {
        for language in [Language::En, Language::Ru, Language::Ko] {
            let plain = unsaved_message(language, false);
            assert_eq!(plain, text(language, Key::UnsavedMessage));
            let warned = unsaved_message(language, true);
            assert!(warned.starts_with(&plain));
            assert!(warned.ends_with(text(language, Key::RecoveryCloseWarning)));
            assert_ne!(warned, plain);
        }
        for key in [
            Key::RecoveryStatusFailed,
            Key::RecoveryCleanupFailed,
            Key::RecoveryRestoreFailed,
            Key::RecoveryDiscardFailed,
            Key::RecoveryCloseWarning,
        ] {
            assert_ne!(text(Language::En, key), text(Language::Ru, key));
        }
    }

    #[test]
    fn localized_errors_keep_paths_and_avoid_document_text() {
        let path = std::path::PathBuf::from(r"C:\Notes\файл.txt");
        let read = ReadFileError::NotFound(path.clone());
        let en = read_error_message(Language::En, &read);
        let ru = read_error_message(Language::Ru, &read);
        assert!(en.contains("файл.txt") && ru.contains("файл.txt"));
        assert!(ru.contains("не найден"));
        let save = SaveError::Conflict(ConflictKind::ModifiedExternally);
        assert!(save_error_message(Language::Ru, &save).contains("изменился на диске"));
        let save = SaveError::ReadOnly(path.clone());
        assert!(save_error_message(Language::Ru, &save).contains("файл.txt"));
        let retargeted = SaveError::Conflict(ConflictKind::Retargeted);
        assert!(save_error_message(Language::En, &retargeted).contains("different file"));
        assert!(save_error_message(Language::Ru, &retargeted).contains("другой файл"));
        assert_ne!(
            conflict_retargeted_message(Language::En, "a.txt"),
            conflict_retargeted_message(Language::Ru, "a.txt")
        );
        let save_as_retargeted = save_as_retargeted_message(Language::En, "chosen-link.txt");
        assert!(save_as_retargeted.contains("chosen-link.txt"));
        assert!(save_as_retargeted.contains("did not write anything"));
        assert!(!save_as_retargeted.contains("opened"));
        assert_ne!(
            save_as_retargeted_message(Language::En, "a.txt"),
            save_as_retargeted_message(Language::Ru, "a.txt")
        );
        let read_loop = ReadFileError::SymlinkLoop(path.clone());
        assert!(read_error_message(Language::En, &read_loop).contains("symbolic link"));
        assert!(read_error_message(Language::Ru, &read_loop).contains("цикл"));
        assert_ne!(
            text(Language::En, Key::FileDialogErrorTitle),
            text(Language::Ru, Key::FileDialogErrorTitle)
        );
        assert!(text(Language::En, Key::FileDialogErrorMessage).contains("unchanged"));
        assert!(text(Language::Ru, Key::FileDialogErrorMessage).contains("не изменён"));
        let temp = std::path::PathBuf::from(r"C:\Notes\.файл.txt.rustypad-1-0.tmp");
        for error in [
            SaveError::SymlinkLoop(path.clone()),
            SaveError::ReplaceRemoveFailed {
                path: path.clone(),
                temp: temp.clone(),
            },
            SaveError::ReplaceMoveFailed {
                path: path.clone(),
                temp: temp.clone(),
            },
            SaveError::ReplaceIncomplete {
                path: path.clone(),
                temp: temp.clone(),
            },
        ] {
            for language in [Language::En, Language::Ru, Language::Ko] {
                assert!(!save_error_message(language, &error).is_empty());
            }
        }
    }
}
