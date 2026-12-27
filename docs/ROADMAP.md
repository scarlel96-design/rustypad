# Roadmap

rustypad grows in small, stable steps. Each milestone ships only after the
previous one is tested and stable. No dates are promised. Editor extras are
frozen while add-on readiness for RustyFiles is completed.

## 0.1.0 — Foundation + Add-on Ready (current)

Foundation:

- Native GPUI window with custom title bar, menus, status bar, dialogs.
- New, Open, Save, Save As; editing, selection, clipboard, Undo/Redo.
- UTF-8 (with/without BOM), Unicode/Cyrillic/emoji, CRLF/LF preservation.
- Unsaved prompts, modified indicator, atomic saves, external-change detection,
  read-only protection, error handling, 16 MB cap.

Add-on Ready (this stage):

- Full `look.json` v1 parsing, `#RRGGBB`/`#RRGGBBAA` palette, live watcher and
  fallback safety; Follow RustyFiles default with explicit local theme override.
- System/Light/Dark/Black themes built from one semantic palette.
- Real window materials: Solid, Mica, Mica Alt, Acrylic (DWM), HyperGlass via
  pinned `rf-glass` with Acrylic/Solid fallbacks; compatible vendored
  `gpui_renderer_d3d11` one-line patch.
- Interface font follow, text scaling 87–125%, English/Russian live localization.
- RustyFiles-compatible CLI (`--theme`, `--lang`, `--open`, `--`, paths).
- Settings outside add-on folder (`%APPDATA%\rustypad`), legacy settings read
  fallback, local unsaved-text recovery snapshots hardened for multi-instance
  use (identity-checked single-record cleanup, synced restore handoff, 2 s max
  interval, surfaced failures, stale-temp salvage).
- Catalog-shaped x64 ZIP, two-job least-privilege tag-driven GitHub Actions
  release workflow (pinned `cargo-audit` 0.23.0, vetted SHA-pinned actions,
  idempotent fail-closed publish), readiness checker, isolated RustyFiles test
  stand, owner-guided lifecycle simulation script, automated real-process
  recovery E2E script, entry/patch templates, full docs.
- Awaiting: owner visual review, public GitHub repository/CI/tag release,
  final registry entry/patch from public release, real public-release install
  check, upstream catalog test with final entry, PR submission and acceptance.

## After add-on acceptance — 0.2.0 Everyday comfort

- Tabs for several documents in one window (with per-tab modified state).
- Find and replace (case sensitivity and whole-word options).
- Optional line numbers.
- Recent files list.
- Font size and monospace font selection in Settings (separate from inherited
  UI font/text scale).
- Drag and drop files onto the window.
- Larger file handling (streaming/chunked view or safely raised limit with tests).

## 0.3.0 — More encodings and recovery

- Explicit support for UTF-16 LE/BE and common legacy encodings with clear
  "save as UTF-8 / keep original encoding" choice; never silent conversion.
- Session restore (reopen last documents and cursor positions).
- Recovery snapshot management UI (list/expiry) on top of 0.1.0 snapshots.
- Find next/previous improvements and replace-all confirmation.

## Later

- Optional syntax highlighting and Markdown preview if lightweight and still
  simple; accessibility review; automated UI tests.
- ARM64 Windows build only if cross-compilation, rf-glass/GPUI build and real
  hardware testing are confirmed; no unverified ARM64 catalog package.
- macOS and Linux ports with their native menus, dialogs, materials/fallbacks.

## Out of scope

- Plugin runtime inside rustypad, LSP, terminal, IDE features.
- Accounts, cloud sync, telemetry, ads, self-updaters, or mandatory network.
- Registry/autostart/file-association changes by the app itself.
