---
name: ui-design
description: RustyFiles-native visual language for rustypad: semantic palette, themes, typography, density, scaling, live look preservation and verification standards.
---

# rustypad UI design (ecosystem-native)

Use when designing, reviewing or implementing any visual/UX change. Read
`docs/ARCHITECTURE.md` and the `gpui`, `hyperglass`, `windows` skills for
technical details. Owner reviews significant visual changes.

## Identity and priorities

- rustypad is a lightweight native plain-text editor and natural RustyFiles
  ecosystem add-on — not a Notepad clone, not a file manager, not VS Code/IDE.
- Follow RustyFiles current look via `look.json` by default; no independent
  decorative design system or stray hard-coded chrome colours.
- Priorities: data safety, RustyFiles compatibility, stability, correctness,
  visual integrity, usability, performance, extras.
- Minimal, calm, predictable UI; every control does something real; no dead
  buttons/stubs; no heavy animations.

## Semantic palette

- 16 semantic colours: `window`, `sidebar`, `content`, `card`, `text`,
  `text_secondary`, `text_tertiary`, `border`, `divider`, `accent`,
  `accent_text`, `hover`, `pressed`, `selection`, `danger`.
- Input from look.json `colors` (and top-level `accent` overriding accent),
  parsed as `#RRGGBB` or `#RRGGBBAA`; unknown/invalid individual values fall
  back to built-in theme defaults (Light/Dark/Black mirror RustyFiles).
- Alpha rules: Solid and Black composite translucent colours over the opaque
  ground (`#F3F3F3`, `#202020`, `#000000`); DWM materials and glass keep raw
  alpha over the backdrop; glass (`material: glass`, shown) uses RustyFiles
  `glass_washes(dark, surface)` replacing window/content alpha.
- Derived roles (accent hover/pressed/soft, backdrop, scrollbar thumbs, close
  button colours) come from the semantic palette; no independent brand accent.
  Accent inherits from Windows for standalone fallback (read-only registry).
- Black theme is opaque pure black, Solid, no materials/HyperGlass.

## Themes and inheritance priority

1. Explicit local override (Settings → Local theme System/Light/Dark/Black)
   replaces theme palette + material with Solid; typography/language still
   follow look.json.
2. Follow RustyFiles (default) with valid look.json.
3. Standalone without look.json: `--theme`/`--lang` if valid, else Windows
   system light/dark, built-in palette, Solid, default UI font, 100% text.
4. Built-in safe palettes/fonts fallback.
- `Settings → Follow RustyFiles` is always available to return to inheritance;
  legacy 0.1.0 settings must never block following.

## Typography, density, layout

- UI font: requested `font` from look.json if installed, else Segoe UI Variable
  Text / Segoe UI / platform fallback. Editor keeps dedicated monospace
  (Cascadia Mono, Cascadia Code, Consolas, Courier New).
- Text scaling: 87 / 93 / 100 / 112 / 125% (`text_percent`, clamped 75..125)
  scales UI text, menus, buttons, dialogs, status bar, related dimensions.
  Base UI 12.5 px, editor 15 px; title bar 40 px × scale (caption buttons
  46 px × scale); status bar 28 px. Menus measured from localized labels.
- Hairline borders, modest radii, compact density, large editing surface;
  follow Windows snap/maximise/resize/controls via native GPUI
  `WindowControlArea`.
- Dialogs block editor (`.occlude()`), wrap text, focus dialog and return
  focus to editor; Enter confirms primary/safe action, Escape cancels (Recovery
  keeps snapshot on Escape/"Not Now").
- Localization: every fixed UI string in `src/i18n.rs` English + Russian;
  unknown language → English; document content never translated. Update both
  languages for label changes.

## Live look preservation (non-negotiable)

- Theme/palette/accent/font/size/language/material/glass updates apply live
  without editor recreation or `TextareaState::set_value`; document text,
  selection, cursor, modified marker and Undo/Redo must survive.
- No repaint/material work when resolved appearance is unchanged.
- State changes sync materials/theme immediately; failures keep last good look.

## Verification standards

- Judge appearance with real captures of the running app, not mockups. Mica/
  Acrylic/HyperGlass require real screen capture over a known background/window
  (PrintWindow is insufficient). Existing real screenshots are in
  `docs/screenshots/` (light, dark, black, HyperGlass over colorful window,
  HyperGlass over real RustyFiles, side-by-side, Russian settings/About,
  English unsaved dialog).
- Check Light/Dark/Black, custom palette, accent, font, all five text sizes,
  menus/dialogs/status, hover/pressed/selection/caret, scaling 125/150% DPI
  (manual), and no clipping/overlap/black rectangles.
- Report honestly: automated tests vs real GUI capture vs simulation vs owner
  manual check vs unverified.
