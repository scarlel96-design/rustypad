//! Embedded SVG assets used by the interface.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// Asset source backed by files compiled into the executable.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "icons/brand-mark.svg" => Some(include_bytes!("../assets/icons/brand-mark.svg")),
            "icons/win-minimize.svg" => Some(include_bytes!("../assets/icons/win-minimize.svg")),
            "icons/win-maximize.svg" => Some(include_bytes!("../assets/icons/win-maximize.svg")),
            "icons/win-restore.svg" => Some(include_bytes!("../assets/icons/win-restore.svg")),
            "icons/win-close.svg" => Some(include_bytes!("../assets/icons/win-close.svg")),
            "icons/check.svg" => Some(include_bytes!("../assets/icons/check.svg")),
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
