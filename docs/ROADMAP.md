# Roadmap

rustypad grows in small, stable steps. Each milestone ships only after the
previous one is tested and stable. No dates are promised. The 0.1.0 add-on was
accepted into the RustyFiles add-on catalog on 2026-12-27 (listed as
`experimental`); 0.2.0 work has started in the uncommitted working tree
(unreleased, version still 0.1.0): the file dialogs and save-safety fixes are
implemented and locally tested, while the features below are still planned.

## 0.1.0 — Foundation + Add-on Ready (released; listed as experimental)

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
  recovery E2E script, catalog entry/patch generation script (old template files
  kept only as historical placeholders), full docs.
- Public release `v0.1.0` built and published by GitHub Actions from the
  clean-history public repository (2026-12-27); catalog entry/patch generated
  from it (script fixes `0635357` + `073a5c4`); public HTTPS
  install/Open/live look/Remove + recovery verified in an isolated RustyFiles
  copy; upstream catalog tests passed with the final entry (13/13 at
  `f93bce69` and `c34d2e7c`; earlier 13/13 at `fc08c41`).
- **Listed in RustyFiles:** PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) merged by
  maintainer `gelenmedya` on 2026-12-27T21:05:44Z (merge commit `c4f5c954`);
  rustypad 0.1.0 is in upstream `addons.json` as a community add-on marked
  `experimental` (24th of 25 entries at verified `main` `b7be8850`, last
  `dockplay`). Maintainer commit `471d0a4c` reformatted only whitespace and
  apostrophes. Remaining manual/unverified checks: DPI 125/150%,
  Cyrillic/IME, full interactive lifecycle script, full appearance-control
  click-through and a real version-to-version update through a second public
  release (planned for 0.2.0).

## 0.2.0 — Dialog and save safety first, then Everyday comfort (in progress, unreleased)

First, post-acceptance fixes (recorded from maintainer review and research):

- **RustyFiles-style file dialogs — implemented in the uncommitted working tree
  (2026-12-28; unreleased).** `src/file_dialog.rs` now uses COM
  `IFileOpenDialog`/`IFileSaveDialog` (STA thread, owner HWND, localized
  title/filter, initial folder/name, overwrite prompt), so RustyFiles' own
  Open/Save picker appears when its per-user integration hook is enabled and
  the modern Windows dialog otherwise. At startup
  `file_dialog::use_default_picker_session` clears inherited
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` (leaving `RUSTYFILES_LOOK`), like RustyNotes.
  Live checks on 2026-12-28 covered hook ON/OFF (Open EN/RU, Save As EN,
  `RUSTYFILES_WINDOWS_DIALOG=1`, `RUSTYFILES_DIALOG_OFF=1`), isolated-env
  picker routing, owner modality and Escape, Russian labels, Save As and
  overwrite through the picker. Still manual/untested: RustyFiles not running
  (the `--pick` path), selecting an existing file in the picker via automated
  click, the real isolated test stand and full lifecycle. It is still not a
  documented add-on API. See `docs/INTEGRATION.md` §3.1.
- **Save safety requested by the maintainer — implemented in the uncommitted
  working tree (2026-12-28; unreleased).** Saving resolves symbolic links and
  junctions and updates the target in place instead of replacing the link;
  existing Windows files are replaced with `ReplaceFileW` (creation time,
  DACL, alternate data streams and hidden attributes preserved locally) while
  new/absent targets still use a sibling temp file and rename. A retargeted
  link is reported as a conflict (`Cancel` / `Reload from Disk` only);
  dangling links, read-only targets behind links, missing folders and link
  loops have explicit handling. Hard links are broken by `ReplaceFileW`;
  EFS/encryption/compression/owner/SACL preservation is not claimed; link
  resolution is best-effort against races. Regression tests cover these cases
  (including a cross-folder symlink test with no temp debris left in the link
  folder), but 8 file-symlink tests skipped on the non-admin development
  machine (Windows error 1314) and must run on CI or a symlink-capable machine.
- **Catalog update flow — not started.** Build the new ZIP by tag-triggered
  GitHub Actions release, update the existing `rustypad` entry in
  `addons.json` (new version, URL, SHA-256, size; replace, do not append a
  duplicate), include a new VirusTotal scan link in the PR, use the
  `docs/addons.md` PR title style (e.g. "rustypad in the add-on list is
  0.2.0"), rerun upstream catalog tests. `scripts/prepare-addon-entry.ps1`
  currently appends and needs a replace-entry mode. The version is still
  0.1.0.

Then the planned "Everyday comfort" features (still planned, not implemented):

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
