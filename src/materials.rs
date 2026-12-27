//! Real window materials and HyperGlass integration.
//!
//! Windows 11 22H2 (build 22621) and later expose Mica, Mica Alt and Acrylic
//! through `DWMWA_SYSTEMBACKDROP_TYPE` (2, 4 and 3). HyperGlass is RustyFiles'
//! own live-glass engine, pulled in as the pinned `rf-glass` crate: it attaches
//! a second DirectComposition target behind GPUI's scene and draws the live
//! screen behind the window through its glass shader.
//!
//! Rules taken from RustyFiles and its add-ons (HyperTask, RustyWallpaper):
//! - The Black theme is always opaque Solid: no materials, no glass.
//! - Where Windows has no system backdrops (Windows 10 and Windows 11 21H2),
//!   Mica, Mica Alt and Acrylic fall back to Solid; HyperGlass may still run,
//!   because it uses Desktop Duplication there.
//! - While HyperGlass is starting the window keeps Mica (or Solid where Mica
//!   is unavailable); once the engine reports `Running`, GPUI's window becomes
//!   transparent so the glass shows through.
//! - If HyperGlass cannot start or fails later it is detached and the window
//!   falls back to Acrylic where available, otherwise to Solid.
//! - Leaving Glass or closing the window always detaches the engine.

use gpui::{Window, WindowBackgroundAppearance};

use crate::look::{GlassValues, MaterialName};

/// First Windows build with `DWMWA_SYSTEMBACKDROP_TYPE` (Windows 11 22H2).
pub const SYSTEM_BACKDROP_BUILD: u32 = 22621;

const DWMSBT_NONE: u32 = 1;
const DWMSBT_MAINWINDOW: u32 = 2;
const DWMSBT_TRANSIENTWINDOW: u32 = 3;
const DWMSBT_TABBEDWINDOW: u32 = 4;

/// Whether this Windows build exposes system backdrop materials. An unknown
/// build (0) counts as capable; the DWM call itself decides and falls back.
pub fn materials_supported(build: u32) -> bool {
    build == 0 || build >= SYSTEM_BACKDROP_BUILD
}

/// What is actually painted behind the window content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppliedMaterial {
    /// Opaque window ground.
    Solid,
    /// Mica backdrop.
    Mica,
    /// Mica Alt backdrop.
    MicaAlt,
    /// Acrylic backdrop.
    Acrylic,
}

impl AppliedMaterial {
    /// Whether the material lets the UI draw with translucent washes.
    pub fn see_through(self) -> bool {
        matches!(self, Self::Mica | Self::MicaAlt | Self::Acrylic)
    }
}

/// Pure material decision including all fallbacks.
///
/// `glass_failed` is set for the current run after `rf-glass` refused or lost
/// the window; choosing another material resets it.
pub fn effective_material(
    requested: MaterialName,
    black_theme: bool,
    build: u32,
    glass_failed: bool,
) -> MaterialName {
    if black_theme {
        return MaterialName::Solid;
    }
    let supported = materials_supported(build);
    match requested {
        MaterialName::Solid => MaterialName::Solid,
        MaterialName::Mica | MaterialName::MicaAlt | MaterialName::Acrylic => {
            if supported {
                requested
            } else {
                MaterialName::Solid
            }
        }
        MaterialName::Glass => {
            if !glass_failed {
                MaterialName::Glass
            } else if supported {
                MaterialName::Acrylic
            } else {
                MaterialName::Solid
            }
        }
    }
}

/// The fallback material after HyperGlass fails for this window.
pub fn glass_fallback(build: u32) -> MaterialName {
    if materials_supported(build) {
        MaterialName::Acrylic
    } else {
        MaterialName::Solid
    }
}

/// State of the HyperGlass engine for the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlassPhase {
    /// No glass attached.
    Off,
    /// Engine attached and preparing its first frame.
    Starting {
        /// Generation of this attach attempt.
        generation: u32,
    },
    /// Engine has drawn at least one frame.
    Running {
        /// Generation of this attach attempt.
        generation: u32,
    },
}

/// Result of one poll of the glass engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PollOutcome {
    /// No glass attached: stop polling.
    Idle,
    /// Engine is still starting: poll again shortly.
    Starting,
    /// Engine is running. `first` marks the transition; `palette_changed`
    /// means the UI must repaint with the glass washes.
    Running {
        /// First poll that observed `Running`.
        first: bool,
        /// Whether the palette mode changed.
        palette_changed: bool,
    },
    /// Engine stopped without a reported failure.
    Stopped,
    /// Engine failed and the fallback material was applied.
    Failed {
        /// The palette mode changed.
        palette_changed: bool,
    },
}

/// Per-window material controller. Owns the HyperGlass attachment and detaches
/// it on drop.
pub struct Materials {
    hwnd: isize,
    requested: MaterialName,
    dark: bool,
    glass_values: GlassValues,
    glass_failed: bool,
    generation: u32,
    /// Base material painted by DWM / GPUI (Mica while glass starts).
    base: AppliedMaterial,
    phase: GlassPhase,
    glass_shown: bool,
}

impl Materials {
    /// Creates a controller for `hwnd` (0 when no native handle is available).
    pub fn new(hwnd: isize) -> Self {
        Self {
            hwnd,
            requested: MaterialName::Solid,
            dark: false,
            glass_values: GlassValues::default(),
            glass_failed: false,
            generation: 0,
            base: AppliedMaterial::Solid,
            phase: GlassPhase::Off,
            glass_shown: false,
        }
    }

    /// The native window handle.
    pub fn hwnd(&self) -> isize {
        self.hwnd
    }

    /// What is actually applied (or being started): `Glass` while attached.
    pub fn applied(&self) -> MaterialName {
        if self.phase != GlassPhase::Off {
            MaterialName::Glass
        } else {
            material_name(self.base)
        }
    }

    /// The base material painted behind content.
    pub fn base(&self) -> AppliedMaterial {
        self.base
    }

    /// Whether a material lets the window be translucent.
    pub fn see_through(&self) -> bool {
        self.glass_shown() || self.base.see_through()
    }

    /// Whether HyperGlass is running and visible behind the UI.
    pub fn glass_shown(&self) -> bool {
        self.glass_shown && matches!(self.phase, GlassPhase::Running { .. })
    }

    /// Current glass generation while attached.
    pub fn glass_generation(&self) -> Option<u32> {
        match self.phase {
            GlassPhase::Off => None,
            GlassPhase::Starting { generation } | GlassPhase::Running { generation } => {
                Some(generation)
            }
        }
    }

    /// Whether `generation` is still the active attached glass attempt.
    pub fn is_glass_active(&self, generation: u32) -> bool {
        self.glass_generation() == Some(generation)
    }

    /// Applies the requested material, starting or stopping HyperGlass as
    /// needed. Returns a glass generation to poll, or `None` when no glass is
    /// attached.
    pub fn sync(
        &mut self,
        window: &mut Window,
        requested: MaterialName,
        dark: bool,
        glass_values: GlassValues,
        black_theme: bool,
    ) -> Option<u32> {
        let hwnd = hwnd_of(window);
        if hwnd != self.hwnd {
            self.detach_glass();
            self.hwnd = hwnd;
            self.phase = GlassPhase::Off;
            self.glass_shown = false;
            self.base = AppliedMaterial::Solid;
        }

        if requested != self.requested {
            if self.requested == MaterialName::Glass && requested != MaterialName::Glass {
                self.detach_glass();
            }
            self.requested = requested;
            // Choosing a material (or coming back to Glass) allows a fresh try.
            self.glass_failed = false;
        }

        if self.hwnd != 0 {
            // The DWM backdrop tint follows the window's immersive dark-mode
            // attribute; keep it in sync with the active theme (light Mica
            // over a dark-mode window rendered as a dark grey).
            set_window_dark_mode(self.hwnd, dark);
        }
        if dark != self.dark {
            self.dark = dark;
            #[cfg(windows)]
            if self.hwnd != 0 && self.phase != GlassPhase::Off {
                rf_glass::set_dark(self.hwnd, dark);
            }
        }

        let glass_values = glass_values.sanitized();
        if glass_values != self.glass_values {
            self.glass_values = glass_values;
            #[cfg(windows)]
            if self.requested == MaterialName::Glass || self.phase != GlassPhase::Off {
                apply_glass_look(glass_values);
            }
        }

        let build = windows_build();
        let effective = effective_material(requested, black_theme, build, self.glass_failed);

        match effective {
            MaterialName::Glass => {
                #[cfg(windows)]
                apply_glass_look(self.glass_values);
                match self.phase {
                    GlassPhase::Off => {
                        // Keep Mica while the engine prepares its first frame,
                        // as RustyFiles does; on systems without Mica stay Solid.
                        let starting_request = if materials_supported(build) {
                            MaterialName::Mica
                        } else {
                            MaterialName::Solid
                        };
                        self.base = apply_base(window, starting_request, self.hwnd);
                        if attach_glass(self.hwnd, dark, self.glass_values) {
                            self.generation = self.generation.wrapping_add(1);
                            self.phase = GlassPhase::Starting {
                                generation: self.generation,
                            };
                            self.glass_shown = false;
                            Some(self.generation)
                        } else {
                            self.glass_failed = true;
                            self.phase = GlassPhase::Off;
                            self.glass_shown = false;
                            self.base = apply_base(window, glass_fallback(build), self.hwnd);
                            None
                        }
                    }
                    GlassPhase::Starting { generation } => Some(generation),
                    GlassPhase::Running { generation } => Some(generation),
                }
            }
            other => {
                if self.phase != GlassPhase::Off {
                    self.detach_glass();
                }
                self.base = apply_base(window, other, self.hwnd);
                None
            }
        }
    }

    /// Polls the engine once. The caller schedules the next look according to
    /// the outcome (about 50 ms while starting, 500 ms while running).
    pub fn poll(&mut self, window: &mut Window) -> PollOutcome {
        let generation = match self.phase {
            GlassPhase::Off => return PollOutcome::Idle,
            GlassPhase::Starting { generation } | GlassPhase::Running { generation } => generation,
        };
        if self.hwnd == 0 {
            self.phase = GlassPhase::Off;
            self.glass_shown = false;
            return PollOutcome::Stopped;
        }
        match query_glass(self.hwnd) {
            GlassReport::Off => {
                self.phase = GlassPhase::Off;
                self.glass_shown = false;
                PollOutcome::Stopped
            }
            GlassReport::Starting => {
                self.phase = GlassPhase::Starting { generation };
                PollOutcome::Starting
            }
            GlassReport::Running => {
                let first = !self.glass_shown;
                self.phase = GlassPhase::Running { generation };
                if first {
                    self.glass_shown = true;
                    // Clear any DWM material before switching to transparent,
                    // matching RustyFiles' rf-gpui backdrop transition.
                    if self.hwnd != 0 {
                        set_dwm_backdrop(self.hwnd, DWMSBT_NONE);
                    }
                    window.set_background_appearance(WindowBackgroundAppearance::Transparent);
                    mark_glass_shown(self.hwnd);
                }
                PollOutcome::Running {
                    first,
                    palette_changed: first,
                }
            }
            GlassReport::Failed => {
                self.glass_failed = true;
                self.detach_glass();
                let build = windows_build();
                self.base = apply_base(window, glass_fallback(build), self.hwnd);
                PollOutcome::Failed {
                    palette_changed: true,
                }
            }
        }
    }

    /// Detaches HyperGlass if attached and resets the glass phase. The caller
    /// still has to apply another base material through [`Self::sync`].
    pub fn detach_glass(&mut self) {
        if self.phase != GlassPhase::Off && self.hwnd != 0 {
            detach_glass_hwnd(self.hwnd);
        }
        self.phase = GlassPhase::Off;
        self.glass_shown = false;
    }

    /// Releases engine resources before the window closes.
    pub fn shutdown(&mut self) {
        self.detach_glass();
    }
}

impl Drop for Materials {
    fn drop(&mut self) {
        self.detach_glass();
    }
}

fn material_name(material: AppliedMaterial) -> MaterialName {
    match material {
        AppliedMaterial::Solid => MaterialName::Solid,
        AppliedMaterial::Mica => MaterialName::Mica,
        AppliedMaterial::MicaAlt => MaterialName::MicaAlt,
        AppliedMaterial::Acrylic => MaterialName::Acrylic,
    }
}

/// The native window handle of a GPUI window, or 0.
#[cfg(windows)]
pub fn hwnd_of(window: &Window) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => handle.hwnd.get(),
        _ => 0,
    }
}

/// Non-Windows builds have no Win32 handle.
#[cfg(not(windows))]
pub fn hwnd_of(_window: &Window) -> isize {
    0
}

/// Applies a base material and returns what was actually achieved.
#[cfg(windows)]
fn apply_base(window: &mut Window, material: MaterialName, hwnd: isize) -> AppliedMaterial {
    let fallback_solid = |window: &mut Window| {
        if hwnd != 0 {
            set_dwm_backdrop(hwnd, DWMSBT_NONE);
        }
        window.set_background_appearance(WindowBackgroundAppearance::Opaque);
        AppliedMaterial::Solid
    };
    if hwnd == 0 || !materials_supported(windows_build()) {
        return fallback_solid(window);
    }
    match material {
        MaterialName::Solid | MaterialName::Glass => fallback_solid(window),
        MaterialName::Mica => {
            clear_accent_policy(window);
            window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
            if set_dwm_backdrop(hwnd, DWMSBT_MAINWINDOW) {
                AppliedMaterial::Mica
            } else {
                fallback_solid(window)
            }
        }
        MaterialName::MicaAlt => {
            clear_accent_policy(window);
            window.set_background_appearance(WindowBackgroundAppearance::MicaAltBackdrop);
            if set_dwm_backdrop(hwnd, DWMSBT_TABBEDWINDOW) {
                AppliedMaterial::MicaAlt
            } else {
                fallback_solid(window)
            }
        }
        MaterialName::Acrylic => {
            // Clear any legacy accent policy left by Transparent/Blurred first:
            // the Mica/Transparent calls do not turn it off themselves, and it
            // would suppress the DWM backdrop. Then keep GPUI in its non-opaque
            // state and ask DWM for the real Windows 11 Acrylic backdrop.
            clear_accent_policy(window);
            window.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
            if set_dwm_backdrop(hwnd, DWMSBT_TRANSIENTWINDOW) {
                AppliedMaterial::Acrylic
            } else {
                fallback_solid(window)
            }
        }
    }
}

#[cfg(windows)]
fn set_window_dark_mode(hwnd: isize, dark: bool) {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
    let value: u32 = u32::from(dark);
    // SAFETY: `hwnd` is the live window handle owned by this process; the
    // attribute reads a BOOL-sized u32 for the duration of the call.
    unsafe {
        let _ = DwmSetWindowAttribute(
            HWND(hwnd as *mut c_void),
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&value as *const u32).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
        );
    }
}

#[cfg(not(windows))]
fn set_window_dark_mode(_hwnd: isize, _dark: bool) {}

/// Clears the legacy accent composition policy left by GPUI's `Transparent`
/// or `Blurred` states. DWM Mica/Acrylic calls do not clear it on their own,
/// and while it is set the DWM system backdrop stays hidden.
#[cfg(windows)]
fn clear_accent_policy(window: &mut Window) {
    window.set_background_appearance(WindowBackgroundAppearance::Opaque);
}

/// Non-Windows builds only have Solid.
#[cfg(not(windows))]
fn apply_base(window: &mut Window, _material: MaterialName, _hwnd: isize) -> AppliedMaterial {
    window.set_background_appearance(WindowBackgroundAppearance::Opaque);
    AppliedMaterial::Solid
}

/// State reported by `rf-glass`.
enum GlassReport {
    Off,
    Starting,
    Running,
    Failed,
}

#[cfg(windows)]
fn query_glass(hwnd: isize) -> GlassReport {
    match rf_glass::state(hwnd) {
        rf_glass::GlassState::Off => GlassReport::Off,
        rf_glass::GlassState::Starting => GlassReport::Starting,
        rf_glass::GlassState::Running => GlassReport::Running,
        rf_glass::GlassState::Failed(_) => GlassReport::Failed,
    }
}

#[cfg(not(windows))]
fn query_glass(_hwnd: isize) -> GlassReport {
    GlassReport::Failed
}

#[cfg(windows)]
fn apply_glass_look(values: GlassValues) {
    let values = values.sanitized();
    rf_glass::set_look(rf_glass::LookParams {
        frost: values.frost,
        tint: values.tint,
        refraction: values.refraction,
        saturation: values.saturation,
    });
    // Main-window behaviour of RustyFiles / RustyWallpaper: keep the user's
    // refraction setting on a maximized window, and do not freeze glass behind
    // the active editor window while it is in front.
    rf_glass::set_flat_maximized(true);
    rf_glass::set_freeze_when_behind(false);
}

#[cfg(windows)]
fn attach_glass(hwnd: isize, dark: bool, values: GlassValues) -> bool {
    if hwnd == 0 {
        return false;
    }
    apply_glass_look(values);
    if !rf_glass::attach(hwnd, dark) {
        rf_glass::detach(hwnd);
        return false;
    }
    rf_glass::set_freezable(hwnd, true);
    true
}

#[cfg(not(windows))]
fn attach_glass(_hwnd: isize, _dark: bool, _values: GlassValues) -> bool {
    false
}

#[cfg(windows)]
fn detach_glass_hwnd(hwnd: isize) {
    rf_glass::detach(hwnd);
}

#[cfg(not(windows))]
fn detach_glass_hwnd(_hwnd: isize) {}

#[cfg(windows)]
fn mark_glass_shown(hwnd: isize) {
    rf_glass::shown(hwnd);
}

#[cfg(not(windows))]
fn mark_glass_shown(_hwnd: isize) {}

#[cfg(windows)]
fn set_dwm_backdrop(hwnd: isize, kind: u32) -> bool {
    use std::ffi::c_void;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{DWMWA_SYSTEMBACKDROP_TYPE, DwmSetWindowAttribute};
    // SAFETY: `hwnd` is the live window handle owned by this process, and the
    // attribute expects a pointer to a u32 with its byte size.
    unsafe {
        DwmSetWindowAttribute(
            HWND(hwnd as *mut c_void),
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&kind as *const u32).cast::<c_void>(),
            std::mem::size_of::<u32>() as u32,
        )
        .is_ok()
    }
}

/// Windows build number from the registry (read once), or 0 when unavailable.
#[cfg(windows)]
pub fn windows_build() -> u32 {
    static BUILD: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *BUILD.get_or_init(read_windows_build)
}

/// Non-Windows builds have no Win32 build number.
#[cfg(not(windows))]
pub fn windows_build() -> u32 {
    0
}

#[cfg(windows)]
fn read_windows_build() -> u32 {
    use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    use windows::core::PCWSTR;
    let key: Vec<u16> = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\0"
        .encode_utf16()
        .collect();
    for name in ["CurrentBuild", "CurrentBuildNumber"] {
        let value: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let mut buffer = [0u16; 32];
        let mut size = (buffer.len() * 2) as u32;
        // SAFETY: key and value names are NUL-terminated UTF-16 buffers; the
        // output buffer and its byte length describe valid writable memory.
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                PCWSTR(key.as_ptr()),
                PCWSTR(value.as_ptr()),
                RRF_RT_REG_SZ,
                None,
                Some(buffer.as_mut_ptr().cast()),
                Some(&mut size),
            )
        };
        if status.is_ok() {
            let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
            if let Ok(text) = String::from_utf16(&buffer[..len])
                && let Ok(number) = text.trim().parse::<u32>()
            {
                return number;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn materials_need_windows_11_22h2_and_solid_is_always_safe() {
        assert!(materials_supported(0));
        assert!(!materials_supported(19045));
        assert!(!materials_supported(22000));
        assert!(!materials_supported(22620));
        assert!(materials_supported(22621));
        assert!(materials_supported(26300));
        for material in [
            MaterialName::Solid,
            MaterialName::Mica,
            MaterialName::MicaAlt,
            MaterialName::Acrylic,
            MaterialName::Glass,
        ] {
            assert_eq!(
                effective_material(material, true, 26300, false),
                MaterialName::Solid
            );
            assert_eq!(
                effective_material(material, true, 0, false),
                MaterialName::Solid
            );
        }
    }

    #[test]
    fn mica_and_acrylic_fall_back_to_solid_without_system_backdrops() {
        assert_eq!(
            effective_material(MaterialName::Mica, false, 19045, false),
            MaterialName::Solid
        );
        assert_eq!(
            effective_material(MaterialName::MicaAlt, false, 22000, false),
            MaterialName::Solid
        );
        assert_eq!(
            effective_material(MaterialName::Acrylic, false, 19045, false),
            MaterialName::Solid
        );
        assert_eq!(
            effective_material(MaterialName::Mica, false, 22621, false),
            MaterialName::Mica
        );
        assert_eq!(
            effective_material(MaterialName::MicaAlt, false, 22621, false),
            MaterialName::MicaAlt
        );
        assert_eq!(
            effective_material(MaterialName::Acrylic, false, 22621, false),
            MaterialName::Acrylic
        );
        assert_eq!(
            effective_material(MaterialName::Glass, false, 19045, false),
            MaterialName::Glass
        );
    }

    #[test]
    fn glass_failure_falls_back_to_acrylic_then_solid() {
        assert_eq!(glass_fallback(26300), MaterialName::Acrylic);
        assert_eq!(glass_fallback(22621), MaterialName::Acrylic);
        assert_eq!(glass_fallback(19045), MaterialName::Solid);
        assert_eq!(
            effective_material(MaterialName::Glass, false, 26300, true),
            MaterialName::Acrylic
        );
        assert_eq!(
            effective_material(MaterialName::Glass, false, 19045, true),
            MaterialName::Solid
        );
        assert_eq!(
            effective_material(MaterialName::Glass, false, 0, true),
            MaterialName::Acrylic
        );
    }
}
