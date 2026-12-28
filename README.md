# rustypad

**Lightweight. Native. Simple.**

rustypad is a free, open-source plain-text editor for Windows, designed as an
independent **community add-on for [RustyFiles](https://github.com/gelenmedya/rustyfiles)**.
It starts quickly, keeps its interface out of the way, follows RustyFiles' look
live, and treats every document as something worth protecting.

rustypad is an independent MIT project. It is not a RustyFiles fork, is not an
official or approved RustyFiles add-on, and is not affiliated with or endorsed by
the RustyFiles author. Public release `v0.1.0` is built by GitHub Actions, and
rustypad 0.1.0 is listed in the RustyFiles add-on catalog as a community add-on
marked **experimental** (catalog PR merged 2026-12-27; every new community add-on
starts experimental).

The current repository version is **0.1.1 — Fixes and integration**, a release
candidate committed locally on `main` (base commit `50229b4` plus local 0.1.1
review/release commits). Local `main` is ahead of `origin/main` (`31ceda6`, the
`v0.1.0` release commit) by the post-0.1.0 local commits; nothing is pushed,
tagged, published or catalogued, and no 0.1.1 catalog entry exists. It contains
the COM file dialogs with the optional RustyFiles picker and safer saves
through symbolic links/junctions with `ReplaceFileW`; see "What is new in
0.1.1" below.

![rustypad in light theme](docs/screenshots/rustypad-light.png)

![rustypad in dark theme](docs/screenshots/rustypad-dark.png)

![rustypad in Black theme](docs/screenshots/rustypad-black.png)

![rustypad with HyperGlass over a colourful window](docs/screenshots/rustypad-glass.png)

![RustyFiles and rustypad side by side with the same dark HyperGlass look](docs/screenshots/rustypad-and-rustyfiles.png)

## Why rustypad

- **Native and small.** Built in Rust with GPUI; no Electron, Chromium, WebView,
  ads, telemetry, accounts, or background network calls.
- **Follows RustyFiles.** Reads `look.json` at startup, watches it while running,
  and applies the theme, semantic palette, accent, interface font, text size,
  language, window material and HyperGlass values live without touching the open
  document, undo history, selection, or cursor.
- **Real window materials.** Solid, Mica, Mica Alt and Acrylic use Windows DWM
  backdrops; HyperGlass uses RustyFiles' own `rf-glass` engine as a pinned git
  dependency, with Acrylic/Solid fallbacks when a material is unavailable.
- **Safe with files.** Refuses binary data, UTF-16/UTF-32 files, invalid UTF-8,
  and oversized files instead of guessing. Saves are atomic and check whether
  the file changed in another program before replacing it. Saving through a
  symbolic link or junction updates the linked file itself (the link is never
  replaced), and existing Windows files are replaced with `ReplaceFileW` so
  creation time, permissions (DACL), hidden/system attributes and alternate data
  streams survive where Windows supports it.
- **Protects unsaved work.** Local recovery snapshots keep unsaved text if
  RustyFiles ends the process during an update or removal, and offer it on the
  next start in a new unsaved document. Restore writes and flushes the restored
  document's own snapshot before releasing the old one, so a forced kill even
  right after Restore keeps the text; multiple rustypad processes share the
  folder safely (each snapshot is removed only by exact identity, never
  folder-wide), and write or cleanup failures are shown in the status bar,
  unsaved prompt and recovery dialog instead of being ignored.
- **Careful with text.** Handles Cyrillic, other Unicode, emoji, UTF-8 with or
  without BOM, and both CRLF and LF line endings.
- **English and Russian.** Interface localization switches live with RustyFiles'
  language; English is the fallback for unsupported languages.

## Implemented in 0.1.0 (foundation; kept in 0.1.1)

- New document, Open, Save, Save As, Exit; single window / single document.
- Editing with selection, clipboard Copy / Cut / Paste, Select All, Undo / Redo.
- Unsaved-change marker, prompts, external-change detection (Cancel / Reload
  from Disk / Overwrite Anyway), read-only protection, error dialogs, 16 MB cap.
- Follow RustyFiles (default), or an explicit local theme override: System,
  Light, Dark, or opaque pure Black; Settings → Follow RustyFiles returns to
  full inheritance. Old 0.1.0 settings never block synchronization.
- `look.json` support for all fields from the official contract: `version`,
  `theme`, `theme_setting`, `language`, `accent`, `font`, `text_percent`,
  `material`, `glass` (`frost`, `tint`, `refraction`, `saturation`, `surface`),
  and all semantic `colors` with `#RRGGBB` / `#RRGGBBAA` alpha handling.
- Live synchronization with 500 ms polling of the small file; corrupt, empty,
  missing, temporary and future-version files keep the last valid look.
- Text scaling for 87 / 93 / 100 / 112 / 125% with dynamic label measurement so
  menus and dialogs fit; DPI is handled in logical pixels by GPUI.
- Window materials: Solid, Mica, Mica Alt, Acrylic, HyperGlass; inactive/active
  resizing and switching work without restarting.
- Interface localization: English and Russian; document text is never translated.
- CLI: `--theme system|light|dark|black`, `--lang <code|system>`, `--open <path>`,
  `--`, optional file path, spaces/Unicode/Cyrillic paths; unknown flags are
  ignored quietly.
- Local recovery snapshots of unsaved text in `%LOCALAPPDATA%\rustypad\recovery`:
  atomic `.json.tmp` writes, ~900 ms debounce after typing stops plus a 2 s
  maximum interval during continuous typing, synchronous `sync_all` flush
  before every unsaved prompt, restore handoff that writes and flushes the new
  snapshot before removing the offered source, dead-process detection,
  record-identity-checked cleanup only (multiple processes share the folder
  safely), startup salvage of complete dead-owner temp files, and visible
  danger warnings for write/cleanup failures.
- Settings in `%APPDATA%\rustypad\settings.json`; recovery in
  `%LOCALAPPDATA%\rustypad\recovery`; never inside the versioned add-on folder.
- Owner scripts: `setup.bat`, `run.bat`, `check.bat`, `build.bat`,
  `package.bat`, `test-addon.bat`, `test-addon-lifecycle.bat`,
  `test-recovery-e2e.bat`, `addon-check.bat`. `cargo-audit` is pinned to
  0.23.0 in CI and the local scripts.
- GitHub Actions CI, and a two-job tag-driven `release.yml` (tag must be on
  `main`; `build` is read-only, `publish` is the only job with
  `contents: write`) that runs fmt/check/clippy/tests/audit (pinned
  `cargo-audit` 0.23.0), builds and verifies `rustypad-<version>-x64.zip`
  (`rustypad-0.1.0-x64.zip` for the 0.1.0 release; `rustypad-0.1.1-x64.zip`
  when tag `v0.1.1` is pushed), checks `Cargo.lock` unchanged, and uploads a
  5-file bundle artifact. The publish job
  verifies the bundle locally without a token, creates and verifies a draft,
  publishes it, and re-verifies the four release assets (ZIP, `.sha256`,
  `rustypad-256.png`, `release-metadata.json`) as `github-actions[bot]`;
  publishing is idempotent for a matching release and fails closed on
  mismatches. A full rerun after publishing rebuilds the ZIP with a new hash
  and fails closed; tags and published releases are never deleted.
- 0.1.0 release tests (historical, 2026-12-27): **115 passed** (75 unit + 18
  `file_io` + 16 `recovery` integration + 6 `startup`); the current 0.1.1
  candidate reports **138 passed** by `cargo test`, of which **127 tests
  actually executed** (81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`)
  and 11 file-symlink test bodies skipped locally — see the 0.1.1 Checks
  section below. `test-recovery-e2e.bat` passed 8/8 locally (`E2E_RECOVERY_OK`, real
  window messages, isolated temp config). On 2026-12-27 the clean-history
  public repository passed **CI** (run `52125419364`) and the two-job release
  workflow (run `52125424062`), publishing `v0.1.0` with 4 assets built by
  GitHub Actions (the earlier draft-asset URL check bug was fixed and confirmed
  live; see [docs/PROJECT_STATUS.md](docs/PROJECT_STATUS.md)).

See [docs/PROJECT_STATUS.md](docs/PROJECT_STATUS.md) for verified results and
remaining work, and [docs/ADDON_COMPLIANCE.md](docs/ADDON_COMPLIANCE.md) for the
requirement-by-requirement audit.

For development inside OpenCode Desktop, the project includes the rustypad
Agent Team configuration (`opencode.jsonc`, `.opencode/agents/`,
`.opencode/commands/`, `.opencode/skills/`): the `orchestrator` primary agent
leads nine specialists under Upstream-First, API-verification and quality-gate
rules. See [docs/AGENT_SYSTEM.md](docs/AGENT_SYSTEM.md) for the architecture.
Owner-only Russian guides are kept locally and ignored by Git; they are not
part of the public repository.

## What is new in 0.1.1 — Fixes and integration (release candidate committed locally, not published yet)

This is the current repository version (`Cargo.toml`, `Cargo.lock` root and the
Windows `VERSIONINFO` are 0.1.1) on top of the local commit `50229b4` ("use COM
file dialogs and preserve file metadata on save") plus local 0.1.1 review/release
commits. It is a committed local release candidate: local `main` is ahead of
`origin/main` (`31ceda6`, `v0.1.0`) by the post-0.1.0 local commits; nothing is
pushed, tagged, published or catalogued, and the catalog still lists 0.1.0. It
fixes the 0.1.0 gaps reported by the RustyFiles maintainer and users.

Review history: round 1 (base commit `50229b4`) was **APPROVE WITH FIXES** (no
BLOCKER/HIGH): MEDIUM retarget-to-missing-target bug and MEDIUM stale
0.1.0/0.2.0 version/docs, plus LOW/NIT items; those fixes are in this
candidate. Round 2 (full v0.1.1 candidate) was **APPROVE WITH FIXES** (no
BLOCKER/HIGH): documentation/wording findings plus optional LOW
fingerprint-consistency hardening; all findings were addressed (docs corrected;
single-resolution fingerprint hardening in `src/file_io.rs`) and the final
delta re-review was confirmed before the local commit. No broader approval
verdict is claimed.

- **Modern file dialogs and the RustyFiles picker.** Open and Save As use the
  Windows COM `IFileOpenDialog`/`IFileSaveDialog` dialogs (dedicated STA
  thread, owner window, localized title/filter, initial folder and name,
  overwrite prompt). RustyFiles' optional per-user integration hook intercepts
  these dialogs, so its own Open/Save picker appears when the user has enabled
  it; otherwise the modern standard Windows dialog is shown. This integration
  is **not a documented add-on API**. Dialog failures other than Cancel are
  reported with a localized error dialog instead of doing nothing; Cancel
  remains a normal "no file chosen". rustypad does **not** modify its
  environment: it leaves `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`,
  `RUSTYFILES_MULTI_INSTANCE` and `RUSTYFILES_LOOK` untouched, so the picker
  stays in the launching RustyFiles instance/config group (in an isolated
  stand it uses the isolated config; when no instance runs in that group the
  picker opens as a separate picker-only RustyFiles process).
- **Safer saves.** Saving resolves symbolic links and directory junctions and
  updates the target in place instead of replacing the link. Existing files on
  Windows are replaced with `ReplaceFileW` (creation time, DACL, alternate data
  streams, hidden and system attributes — asserted by the single local Windows
  preservation test `windows_replace_preserves_hidden_ads_acl_and_creation_time`);
  new files still use a sibling temp file and rename. The temp file is created
  in the target's folder (not beside the link when the link points to another
  folder), and the temporary path shown in 1175/1176/1177 error messages is
  displayed without the `\\?\` / `\\?\UNC\` prefix. A symbolic link retargeted
  to a different file after opening/last save is reported as a conflict
  (`Cancel` / `Reload from Disk` only — rustypad does not write to the new
  target). Review fixes in 0.1.1 make a link retargeted to a **missing** target
  (or to a directory, or a changed junction parent) a conflict too, instead of
  offering "Save Again" that could create a file at an unexpected target; a
  Save As retarget race for a different chosen path shows an error instead of
  offering Reload into a foreign link. Reading through a link loop gives a
  localized English/Russian error, and read-only targets behind a link are
  refused; dangling links are kept (saving through one creates the target when
  its folder exists). `ReplaceFileW` breaks hard links (other hard-link names
  keep the old content). Existing paths are compared by their exact canonical
  final path (on-disk case and long names instead of 8.3 aliases; distinct
  files in case-sensitive folders stay distinct), with an
  ASCII-case-insensitive fallback only when paths are missing or cannot be
  canonicalized. Known limits: EFS/encryption/compression/owner/SACL
  preservation is not claimed or verified; EFS detection is not implemented;
  a link swap between the final check and the replace, an external change
  between the second hash check and the replace, and a concurrently appeared
  file for a new/absent target are best-effort races; a kept error temp file
  inherits the folder's ACL.
- **Checks:** full `check.bat` (`RUSTYPAD_NO_PAUSE=1`) passed on 2026-12-28
  (fmt `--check`, check, clippy `-D warnings`, tests, debug + release builds,
  `cargo audit` 0.23.0 exit 0 with the two allowed unmaintained-crate
  warnings). `cargo test` reports **138 passed**; **127 tests actually executed**
  = 81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`; **11 file-symlink test
  bodies skipped locally** on this non-admin machine because Developer Mode is
  off (Windows error 1314; explicit `SKIP`; the helper panics/fails instead of
  skipping when `CI`/`GITHUB_ACTIONS` is set). The 11 skipped bodies are not
  counted as verified and must run on CI or a symlink-capable machine (Developer
  Mode or elevated). The junction retarget, hard-link and single Windows
  preservation test (`windows_replace_preserves_hidden_ads_acl_and_creation_time`,
  asserting hidden and system attributes plus DACL, ADS and creation time) ran
  and passed locally. `test-recovery-e2e.bat` passed 8/8 (`E2E_RECOVERY_OK`).
  `cargo audit` 0.23.0 exit 0 with two allowed warnings; third-party pins in
  `Cargo.lock` are unchanged and no crates were added. Review status: round 1
  **APPROVE WITH FIXES** on `50229b4`, round 2 **APPROVE WITH FIXES** on the
  full v0.1.1 candidate (no BLOCKER/HIGH); all findings addressed, final delta
  re-review confirmed. `save_as_retargeted_message` EN/RU strings and the pure
  `is_retargeted`/retarget logic are unit/integration tested; the app branch
  (`is_open_document_path`/`handle_save_error`) is code-inspected only, the
  Save As retarget race was not injected live, and that race itself is not
  automated.
- **Local package (not catalog provenance):** `package.bat` built
  `dist\rustypad-0.1.1-x64.zip` (6,550,352 bytes, SHA-256
  `fa8bc3601cbf98a7a1c5030e499370cdc68121d6a7f37f1fa58c7707a835ab78`,
  `origin: local-build`). This is a local build hash/size only, **never** for
  the catalog. `addon-check.bat` reports Stage A PASS; Stages B/C need a real
  public release and generated artifacts.
- **Still pending for 0.1.1:** owner push of `main`, tag `v0.1.1` and the
  GitHub Actions release, public update verification from 0.1.0, catalog entry
  replacement (the rewritten `scripts\prepare-addon-entry.ps1` replaces the
  existing entry in place; run it against the real release), new VirusTotal
  link in the catalog PR, and owner manual checks.
- **Not part of 0.1.1:** the planned "Everyday comfort" features (tabs,
  find/replace, line numbers, recent files, font selection, drag and drop,
  larger files) are future **0.2.0** work and are not implemented.
- **RustyFiles default-editor integration is not implemented.** RustyFiles has
  no generic add-on settings or editor-registration API; its
  Settings → System → Tools → Text editor (F4) stores a single program path
  (`text_editor_path`) and launches every selected file in one process with no
  theme/look arguments. rustypad accepts only one path, so multi-select F4
  opens only the first file. A manual workaround exists: in RustyFiles choose
  Settings → System → Tools → Text editor → Browse and pick
  `%LOCALAPPDATA%\rustyfiles-addons\rustypad\current\rustypad.exe` (installed
  copies only; portable/isolated copies have no `current` junction and
  versioned paths break after updates). rustypad never changes that setting
  itself. A "Use rustypad as the default text editor" page/toggle requires
  upstream RustyFiles changes. See [docs/INTEGRATION.md](docs/INTEGRATION.md).

### Planned for 0.2.0 (not implemented)

Tabs, find and replace, line numbers, recent files, font selection, drag and
drop, and larger files are planned for 0.2.0 only. They are not in 0.1.1.

## Platforms

- **Windows 11 x64** is the current target and the only platform verified.
- Windows 11 ARM64 is **not** built or claimed yet; no ARM64 catalog package is
  published. It can be evaluated later once a cross-build and real hardware test
  are possible.
- macOS and Linux are future goals; the non-UI core is portable Rust, but the
  windowing, materials, materials fallbacks, and native dialogs target Windows.

## Build from source (Windows 11 x64)

Requirements: Git for Windows, Rust **1.100.0** via rustup, and Visual Studio
Build Tools 2022 with **Desktop development with C++**. `setup.bat` checks the
environment, installs the pinned toolchain, fetches dependencies (including the
pinned `rf-glass` git dependency) and installs (or replaces with) the pinned
`cargo-audit` **0.23.0** if needed.

1. Double-click `setup.bat` once.
2. `run.bat` builds the debug binary and starts rustypad (file arguments are
   forwarded).
3. `check.bat` runs formatting, `cargo check`, Clippy, tests, debug and release
   builds, and `cargo audit` (requires `cargo-audit` 0.23.0; if it reports a
   version problem, run `setup.bat` once and retry).
4. `build.bat` creates the optimized `target\release\rustypad.exe`.
5. `package.bat` creates the RustyFiles-shaped package in `dist\` for the
   current version (0.1.1: `rustypad-0.1.1-x64.zip`, `.sha256`,
   `rustypad-256.png`, `package-manifest.json` marked `origin: local-build`;
   never for the catalog).
6. `test-addon.bat` prepares an isolated RustyFiles test stand in
   `dist\test-addon\` and launches a separate copy of RustyFiles with its own
   config, local manifest and `RUSTYFILES_MULTI_INSTANCE=1`; `-SkipPackage
   -PublicEntry dist\addons-entry.json` uses the generated public-release entry
   instead of the local manifest.
7. `addon-check.bat` prints a simple readiness report. On 2026-12-28 Stage A
   passes; Stages B/C are pending until a real 0.1.1 release exists and
   `dist\release-metadata.json` plus a 0.1.1-generated entry are present (the
   old `dist\addons-entry.json` is the 0.1.0 local artifact).
8. Optional local checks: `test-recovery-e2e.bat` drives the built
   `rustypad.exe` with real window messages in an isolated temp config and
   prints `E2E_RECOVERY_OK` (needs an interactive Windows desktop; not part of
   `check.bat` or CI). `test-addon-lifecycle.bat` is an owner-guided check of
   Remove and a local Update simulation (the current version → next patch
   version using the same bytes; currently 0.1.1 → 0.1.2) in the isolated stand
   only; when the Update phase offers the kept recovery snapshot, press **Not
   Now / Escape** (see `docs/RELEASE.md`). Both are local checks, not a
   substitute for the public HTTPS release test.
9. `prepare-addon-entry.ps1` generates the catalog entry update after a real
   public release: it finds the one existing `rustypad` entry in upstream
   `addons.json`, replaces only its version/release URL/SHA-256/size (and
   release-layout icon/screenshot links) in place, and writes
   `dist\addons-entry.json`, `dist\addons.patch`, `dist\addons.json.new`.
   `-UpstreamAddonsPath` exists only for offline patch-generation tests; release
   provenance still requires the public GitHub release.

Builds are **not code-signed**, so SmartScreen may warn about downloaded or
built binaries.

## Using rustypad

- **File:** New (`Ctrl+N`), Open (`Ctrl+O`), Save (`Ctrl+S`), Save As
  (`Ctrl+Shift+S`), Exit (`Alt+F4`).
- **Edit:** Undo (`Ctrl+Z`), Redo (`Ctrl+Y` / `Ctrl+Shift+Z`), Cut, Copy, Paste,
  Select All.
- **View:** Word Wrap (remembered locally).
- **Settings:** Follow RustyFiles (default), local theme System / Light / Dark /
  Black, About rustypad.

Command line:

```powershell
rustypad.exe
rustypad.exe "C:\Notes\My file.txt"
rustypad.exe --theme dark --lang ru "C:\Заметки\список.txt"
rustypad.exe --open "C:\Notes\файл с пробелами.txt"
rustypad.exe -- --name-that-starts-with-dashes.txt
```

Unknown long flags are ignored; an unknown `--flag value` tentatively consumes
the next non-flag word so future flags cannot be mistaken for a file path. Use
`--open` or `--` when a document path is ambiguous.

## Following RustyFiles (`look.json`)

- Path: `RUSTYFILES_LOOK` when RustyFiles starts rustypad, otherwise
  `look.json` two folders above the program folder
  (`<add-ons folder>\rustypad\<version>\rustypad.exe` → `<add-ons folder>\look.json`).
- Without a valid file, rustypad starts stand-alone with Windows' system theme
  (or `--theme`), Solid material, and system/CLI language.
- Priority: explicit local theme override > `look.json` > `--theme`/`--lang` >
  Windows system values > safe defaults.
- Appearance updates never write `look.json`; rustypad is only a consumer.
- Interface font and text size follow `look.json` even when a local theme
  override is active; the editor keeps a separate monospace font.
- The 16 semantic colours are applied to the whole interface; alpha colours are
  kept over DWM materials/HyperGlass and composited over the opaque ground for
  Solid and Black.

### Settings and data

Settings (`%APPDATA%\rustypad\settings.json`) contain no document text:

```json
{
  "appearance": "follow_rusty_files",
  "theme": "system",
  "word_wrap": true
}
```

Set `"appearance": "local"` and a `"theme"` (`system`, `light`, `dark`, `black`)
to override the theme locally. The legacy `%APPDATA%\RustyPad\settings.json` from
0.1.0 is read as a fallback; its old `theme` value never blocks following
RustyFiles.

Recovery snapshots (`%LOCALAPPDATA%\rustypad\recovery`) hold unsaved text only
while a document is modified and are removed after a save, discard, or clean
close. They are kept outside the add-on folder so RustyFiles updates/removals do
not delete them. Restoring copies the text into a new untitled modified
document, writes and flushes that document's new snapshot before removing the
offered source, and offers only one dead-process snapshot per start (siblings
stay for later starts). Corrupt, future-version, mismatched and unrelated files
are never deleted. `RUSTYPAD_CONFIG_DIR` redirects settings and recovery to an
isolated folder for tests. `cargo-audit` is pinned to 0.23.0; the current
audit has no known vulnerabilities and two allowed unmaintained transitive
warnings (`paste 1.0.15`, `ttf-parser 0.25.1`).

## RustyFiles integration and catalog status

- The catalog id and executable are `rustypad` / `rustypad.exe`.
- The official package has `rustypad.exe` at the ZIP root, plus README, LICENSE
  and THIRD_PARTY_NOTICES.
- Public release `v0.1.0`:
  <https://github.com/thebefast6239/rustypad/releases/tag/v0.1.0> —
  `rustypad-0.1.0-x64.zip` (6,528,740 bytes, SHA-256
  `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`), built and
  attached by GitHub Actions (`github-actions[bot]`) from tag `v0.1.0`.
- RustyFiles passes `--theme <...> --lang <...>` and `RUSTYFILES_LOOK`; rustypad
  accepts them. rustypad makes **no registry or system changes**, has no startup
  entry, no self-updater, and needs no `uninstall` argument. RustyFiles does not
  provide a generic add-on API to open an arbitrary selected file (see
  [docs/INTEGRATION.md](docs/INTEGRATION.md)); its **Settings → File types** can
  pass a file path as a normal argument.
- `rustypad` 0.1.0 **is listed** in RustyFiles' `addons.json` as a community
  add-on marked `experimental`: PR
  [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) was merged by
  maintainer `gelenmedya` on 2026-12-27T21:05:44Z; the entry was reformatted by
  the maintainer in `471d0a4c` without semantic changes. A fresh upstream audit
  on 2026-12-28 (upstream `main` `fc23e843`, `v1.3.5-beta.3`) found
  `docs/addons.md` unchanged since `52ab3c6c` and `addons.json` byte-identical
  to the previous baseline (25 entries, rustypad 24th at index 23, last
  `dockplay`); no add-on contract or `look.json` change. The public 0.1.0
  release was installed/opened/live-look/removed from the public HTTPS release
  in an isolated RustyFiles copy, and upstream catalog tests passed with the
  final entry before the merge. rustypad remains an independent community
  add-on.
- The 0.1.1 candidate (see "What is new in 0.1.1" above) is not released and
  not in the catalog. An isolated local stand on 2026-12-28 verified a public
  0.1.0 install, local update simulation to the local 0.1.1 package (settings
  and recovery preserved), Remove with unsaved text, standalone restore and
  live look following after the update; a real version-to-version update via a
  **public** 0.1.1 release is still untested. The RustyFiles
  Settings/editor integration requested for rustypad is **not implemented**:
  the catalog contract has no generic add-on settings or editor role; see the
  0.1.1 notes above and [docs/INTEGRATION.md](docs/INTEGRATION.md).
- See [docs/ADDON_SUBMISSION.md](docs/ADDON_SUBMISSION.md) (0.1.0 historical PR
  record and 0.1.1 update draft), [docs/INTEGRATION.md](docs/INTEGRATION.md),
  and [docs/RELEASE.md](docs/RELEASE.md).

## Project documents

- [docs/PROJECT_STATUS.md](docs/PROJECT_STATUS.md) — verified state, test
  results, known limitations, next tasks.
- [docs/ADDON_COMPLIANCE.md](docs/ADDON_COMPLIANCE.md) — audit against official
  RustyFiles add-on requirements with status and evidence.
- [docs/ROADMAP.md](docs/ROADMAP.md) — milestones; 0.1.1 (fixes and
  integration) is the current release candidate; 0.2.0 "Everyday comfort"
  features are planned only.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — how the code works.
- [docs/INTEGRATION.md](docs/INTEGRATION.md) — upstream research at the pinned
  and freshly checked RustyFiles commits and integration details.
- [docs/RELEASE.md](docs/RELEASE.md) - release process and provenance.
- [AGENTS.md](AGENTS.md) - rules for AI agents working on the project.

Owner-only Russian guides (`OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`,
`docs/MANUAL_TESTING.md`) are kept locally, ignored by Git, and not published
in the public repository.

## Contributing and license

Contributions are welcome; read [CONTRIBUTING.md](CONTRIBUTING.md),
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), and [SECURITY.md](SECURITY.md).
rustypad is released under the [MIT License](LICENSE). Third-party components,
including the pinned `rf-glass` dependency from RustyFiles and the locally
patched `gpui_renderer_d3d11`, are listed in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
