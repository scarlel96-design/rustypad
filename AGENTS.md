# AGENTS.md — Working on rustypad

This file is the permanent operating manual for every AI agent working on
rustypad. Read it fully, together with `docs/PROJECT_STATUS.md`,
`docs/ARCHITECTURE.md`, and `docs/ROADMAP.md`, before changing anything.

## 1. Project goals

rustypad is a free, open-source, lightweight native plain-text editor for
Windows, inspired by Windows Notepad and built as an independent community
add-on for the [RustyFiles](https://github.com/gelenmedya/rustyfiles) desktop
ecosystem. Slogan: **Lightweight. Native. Simple.** The product name is
lowercase: **rustypad**.

Non-negotiable principles, in priority order:

1. **User data safety.** Never risk corrupting or silently overwriting a file.
2. **Stability.** A smaller working feature is better than a larger fragile one.
3. **Correctness.** Unicode, line endings, encodings, and error paths must be right.
4. **Usability.** Minimal, calm, predictable interface; no dead buttons or stubs.
5. **Performance.** Fast startup, low memory use, responsive editing.
6. **Extras.** Only after the foundation is solid.

rustypad is not a RustyFiles fork, not a VS Code clone, and not an IDE. Do not
add telemetry, analytics, ads, accounts, background network calls, or optional
web technology in the UI. The project is MIT licensed; the released version is
`0.1.0` (Semantic Versioning; `Cargo.toml` is still `0.1.0` while uncommitted
0.2.0 work is in the working tree, unreleased until the version is bumped).
The target is Windows 11 x64; keep non-UI code portable.

## 2. Ownership and communication

- The human owner is a non-programmer product owner. Communicate with the owner
  **in Russian**, using simple language.
- Source code, comments, identifiers, commit messages, public documentation,
  and issue/PR text must be **in English**.
- `OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`, and `docs/MANUAL_TESTING.md` are for
  the owner, are in Russian, and are local-only: listed in `.gitignore`, never
  committed and never published in the public repository.
- The owner makes product, design, and publication decisions. Ask the owner when
  a decision is genuinely theirs, when admin/UAC authorization is needed, when
  there is data-loss risk, or when an external publication is involved.
- Do not ask permission for small reversible technical steps. Make sensible
  technical decisions and explain them briefly afterwards.
- Never claim tests passed unless they were actually run. Distinguish automated
  tests, manual checks, and unverified areas.
- The owner works with the engineering team through **OpenCode Desktop** and the
  **orchestrator** primary agent (see `docs/AGENT_SYSTEM.md` and the Russian
  section in `OWNER_GUIDE.md`). The owner describes goals in plain language;
  the orchestrator chooses minimal specialists, controls write access and
  reports in Russian. Do not require the owner to switch agents manually.

## 3. Technology stack (verified baseline)

- **Rust 1.100.0**, edition 2024, pinned in `rust-toolchain.toml`.
- **GPUI 0.3.0** (`gpui`, `gpui_platform`) from crates.io for the native GPU UI.
- **gpui-component 1.1.0** is used only for its multiline text editing engine
  (`gpui_component::input::{Textarea, TextareaState}`) and related edit actions.
  The chrome (title bar, menus, status bar, dialogs, palette) is rustypad's own.
  Re-evaluate this dependency before adding more of the component library.
- **rf-glass** (RustyFiles' HyperGlass engine) as a pinned git dependency:
  `https://github.com/gelenmedya/rustyfiles`, rev
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8`. Never float it to `main`.
- **Vendored `gpui_renderer_d3d11` 0.3.0** under `vendor/gpui_renderer_d3d11`
  with one line changed (`CreateTargetForHwnd(hwnd, true)` instead of `false`)
  so `rf-glass` can compose its glass target behind GPUI's scene; this matches
  RustyFiles' `rf-gpui` fork and is wired through `[patch.crates-io]`. See that
  folder's `README.md` and `THIRD_PARTY_NOTICES.md`. Do not change it further
  without documenting the reason and checking license notices.
- **Windows API bindings** (`windows` 0.62, still 0.62.2 in `Cargo.lock`):
  modern COM Open / Save As dialogs (`IFileOpenDialog`/`IFileSaveDialog`) on a
  dedicated STA thread with owner HWND, localized title/filters, initial
  folder/name and overwrite prompt; `ReplaceFileW` for existing save targets
  (`Win32_Storage_FileSystem`); DWM backdrops and dark mode
  (`DWMWA_SYSTEMBACKDROP_TYPE`, `DWMWA_USE_IMMERSIVE_DARK_MODE`); read-only
  system accent lookup; UI language; process liveness for recovery. Cargo
  features currently enabled: `Win32_Foundation`, `Win32_Globalization`,
  `Win32_Graphics_Dwm`, `Win32_Security` + `Win32_Security_Authorization`
  (DACL test), `Win32_System_Com`, `Win32_System_Registry`,
  `Win32_Storage_FileSystem`, `Win32_System_Threading`, `Win32_UI_Shell` +
  `Win32_UI_Shell_Common`; `Win32_UI_Controls_Dialogs` was removed.
- **serde / serde_json** for settings, recovery snapshots and `look.json`.
- **sha2** for disk fingerprints; **thiserror** for typed I/O errors.
- **embed-resource** (build dependency) for the Windows icon and version resource.
- No Electron, Chromium, WebView, web UI framework, async runtime, database, or
  network client.

Before changing the stack, check current compatibility and document the reason.
Do not silently replace GPUI. Do not add a dependency without a concrete need.

## 4. Architecture summary

Read `docs/ARCHITECTURE.md` for details. Key modules:

- `src/cli.rs` — startup argument parsing (`--theme system|light|dark|black`,
  `--lang <code|system>`, `--open <path>`, `--`, optional file path); unknown
  long flags quietly consume a following non-flag value; tests cover ambiguous
  arguments, spaces, Unicode paths, and unknown future flags.
- `src/file_io.rs` — conservative UTF-8 reading (BOM handling, binary/control
  refusal, 16 MB limit), newline normalization/restoration, SHA-256 + metadata
  fingerprints (including `resolved_target`), external-change detection, and
  symlink/junction-aware saving (`resolve_target` canonicalizes the parent and
  follows the leaf link chain up to 64 hops; the target is updated in place,
  never the link). Existing Windows targets use `ReplaceFileW` (creation
  time/DACL/ADS/hidden preserved; flags 0; temp in target folder; handle
  closed); new/absent targets and non-Windows use a sibling temp file + rename.
  A retargeted link is `ConflictKind::Retargeted`; dangling links keep the link
  and create the target when its folder exists; loops are `SymlinkLoop`;
  `ReplaceFileW` errors 2/5/32/33/1175/1176/1177 are mapped and 1175–1177 keep
  the temp with explicit messages whose temp path is shown without the
  `\\?\`/`\\?\UNC\` prefix (`display_path`) and worded "temporary file" /
  "во временном файле". Hard links are broken; EFS/owner/SACL preservation is
  not claimed; `same_file_path` resolves links first, compares existing paths
  by exact canonical final path (on-disk case/long name, distinct files in
  case-sensitive dirs stay distinct), treats differing existence as different,
  and uses an ASCII-case-insensitive fallback only when both paths are missing
  or cannot be canonicalized.
- `src/file_dialog.rs` — COM `IFileOpenDialog`/`IFileSaveDialog` dialogs with
  localized titles/filters, dedicated STA thread, owner HWND, `SetFolder` via
  `SHCreateItemFromParsingName` (strips `\\?\` verbatim prefix), initial
  Save As name, standard overwrite prompt, `GetResult`/`GetDisplayName` +
  `CoTaskMemFree`; cancel/error returns `None`. `use_default_picker_session`
  (called once at the start of `app::run` before threads) clears
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` so the optional RustyFiles per-user picker hook
  (not a documented add-on API) reaches the normal RustyFiles session;
  `RUSTYFILES_LOOK` is left untouched.
- `src/document.rs` — in-memory document metadata, modified comparison, cursor
  position helpers.
- `src/look.rs` — RustyFiles `look.json` contract: strict `#RRGGBB`/`#RRGGBBAA`,
  all 16 semantic colours (`window`, `sidebar`, `content`, `card`, `text`,
  `text_secondary`, `text_tertiary`, `border`, `divider`, `accent`,
  `accent_text`, `hover`, `pressed`, `selection`, `danger`), theme, accent,
  font, text size, language, material, glass values, path resolution
  (`RUSTYFILES_LOOK` or two folders above the exe), and a polling watcher that
  keeps the last valid look through deletion/corruption/future versions.
- `src/theme.rs` — appearance priority (local override > look.json > `--theme` >
  Windows system > safe defaults), built-in light/dark/Black palettes matching
  RustyFiles, alpha composition over opaque ground vs raw over materials,
  `glass_washes` (surface 0..100), derived roles, font resolution, and
  gpui-component theme sync.
- `src/materials.rs` — real window materials: Solid, Mica, Mica Alt, Acrylic via
  DWM; HyperGlass via `rf-glass` with transparent GPUI window after `Running`.
  Fallbacks: Black → Solid; no system backdrops → Solid; glass failure → Acrylic
  (or Solid where unavailable). Detaches glass on material change and drop.
- `src/i18n.rs` — every user-visible string, English + Russian, English fallback
  for unknown languages; localized file errors; native dialog labels.
- `src/recovery.rs` — local atomic snapshots of unsaved text in
  `%LOCALAPPDATA%\rustypad\recovery` (or `<RUSTYPAD_CONFIG_DIR>\recovery`):
  canonical `recovery-<pid>-<stamp>.json` names validated against the JSON
  (`version` 1, matching `pid`/`stamp`), dead-process detection, single-record
  identity-checked removal (`remove_record_checked`; never folder-wide
  deletion), `handoff_restore` (writes and `sync_all`-flushes the restored
  document's new snapshot before removing the offered source), and
  `cleanup_stale_temps` for canonically named `.json.tmp` files of dead owners.
- `src/settings.rs` — JSON settings in `%APPDATA%\rustypad\settings.json`
  (legacy 0.1.0 `%APPDATA%\RustyPad\settings.json` read fallback without
  enabling a local theme override); `RUSTYPAD_CONFIG_DIR` isolation override;
  `appearance` is `follow_rusty_files` by default.
- `src/app.rs` — GPUI editor view, menus (including Follow RustyFiles / local
  theme), dialogs, look polling, glass polling, recovery state machine
  (900 ms trailing debounce + single 2 s max-interval watchdog, synchronous
  pre-prompt flush, inline dialog errors, status-bar recovery warnings),
  dynamic UI measurement/scaling, and rendering.
- `src/main.rs` / `src/lib.rs` — GUI entry point and module exports.

The app is single-window and single-document. Multiple processes are allowed.

Agent-team files are separate from the product: `opencode.jsonc`,
`.opencode/agents/`, `.opencode/commands/`, `.opencode/skills/` are versioned;
local `.agent/` state (`state.json`, `current-task.md`, `reports/`) is ignored
by Git. `docs/AGENT_SYSTEM.md` documents the team architecture.

## 5. Coding rules

- Follow the existing module structure and naming; prefer small, concrete
  functions over speculative abstractions. No empty placeholder modules.
- Keep file I/O, document, look, theme, settings, i18n, recovery, and material
  decision logic independent from GPUI window rendering where practical so they
  stay testable.
- Error handling: return typed errors for expected failures; never `.unwrap()` /
  `.expect()` on user input, file system, or external data in production paths.
  `expect` is acceptable only for build-time/invariant checks.
- No `unsafe` unless there is no reasonable safe alternative; any `unsafe` needs
  a `// SAFETY:` comment and justification.
- Never silently convert unknown encodings or overwrite externally modified
  files. New save paths must go through `file_io::write_text_file`.
- Never include document contents in logs, error messages, settings, crash
  reports, or filenames. Recovery snapshots are the only place document text is
  persisted, and only in the dedicated recovery folder. Do not add a logger or
  network code.
- Never write settings inside the versioned add-on folder.
- Keep user-visible strings in `src/i18n.rs`; do not hard-code UI text in
  several places. Keep document contents untranslated.
- Run `cargo fmt --all` and keep
  `cargo clippy --all-targets --locked -- -D warnings` clean.
- Add tests for new behaviour: unit tests for pure logic, integration tests
  under `tests/`. Use temporary directories; never touch real user documents.
- Keep comments and docs truthful. Update documentation in the same change.

## 6. UI requirements

- Visual language follows RustyFiles: warm neutral surfaces from the resolved
  palette, restrained accent, Segoe UI Variable Text for chrome (or the font in
  `look.json`), Cascadia Mono/Consolas for editing, hairline borders, modest
  radii, no decorative gradients or heavy animations.
- Use the semantic palette for everything: title bar, menus, dropdowns, buttons,
  hover/pressed, editor surface, caret, selection, status bar, dialogs, warnings,
  scrollbars, borders, dividers, icons. No independent decorative accent.
- Compact layout: 40 px title bar scaled by `text_percent` (menus are measured
  from their localized labels), 28 px status bar, large editing surface.
- `gpui-component`'s editor must receive rustypad's active palette (including
  alpha-composited backgrounds, accent caret, selection, mono font/size).
- Follow RustyFiles by default; local theme override (`System`, `Light`, `Dark`,
  `Black`) must be explicit and reversible via Settings → Follow RustyFiles.
- Black is opaque pure black with no materials or glass.
- Real window materials only: Solid, Mica, Mica Alt, Acrylic (DWM), HyperGlass
  (`rf-glass`). Do not claim material support for a visual imitation.
- Use GPUI native window controls (`window_control_area`) and preserve Windows
  snap, double-click maximize, resize, minimize/maximize/restore.
- Dialogs block the editor, wrap text, focus the dialog, and return focus to the
  editor. Enter confirms the safe/primary action (Restore in recovery), Escape
  cancels/defers.
- Every control must do something real. No dead buttons or stubs.
- Show significant visual changes to the owner for review before considering
  them final. Mica/Acrylic/HyperGlass cannot be fully judged through
  `PrintWindow`; use real screen captures over a known background/window.
- Any UI label change must be made in both English and Russian.

## 7. Git and release rules

- **Never run `git push`.** The owner pushes manually. This applies to every
  agent including subagents; policies hard-deny `git push` and related direct
  commands, and instructions forbid bypassing them through scripts/API.
- Never force-push, rewrite history, delete branches, publish GitHub Releases,
  create public repositories, send release tags, or open pull requests without
  explicit owner approval. Do not contact the RustyFiles author on the owner's
  behalf. Never run `git reset --hard`, destructive `git clean`, `gh repo
  create`, `gh pr create`, `gh release create/upload`, or `cargo publish`.
- Use Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`,
  `chore:`, `ci:`). Keep commits small and logically complete, after checks pass.
- Do not commit `target/`, `dist/`, logs, local IDE settings, secrets, tokens,
  private keys, user documents, or environment tooling (`.agents/`,
  `skills-lock.json` are ignored).
- Release rules from RustyFiles `docs/addons.md` (audited at revision
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8`):
  - Public source under an open-source license in its own repository.
  - The catalog ZIP is built by the repository's public GitHub Actions workflow
    from the `vX.Y.Z` tag and attached to that tag's release by
    `github-actions[bot]`; never uploaded by hand.
  - Catalog entry pins URL, SHA-256 and size; RustyFiles refuses anything else.
  - No self-updating, no startup entries, no admin rights, no unexpected network.
  - No `uninstall` argument unless the add-on changes something outside its own
    folder and settings. rustypad currently changes no such thing, so it has no
    `uninstall` field. If that ever changes, add a safe, idempotent `--uninstall`.
  - `look.json` live following is mandatory.
  - Tag push triggers `release.yml`; a normal push to `main` must never publish.
  - The tagged commit must be on `main`: `release.yml` requires the compare API
    status `GITHUB_SHA...main` to be `ahead` or `identical`, and the remote tag
    to resolve to `GITHUB_SHA`. `Cargo.lock` is verified tracked and unchanged
    (diff/status/SHA-256) after packaging.
  - `release.yml` uses two jobs: `build` (`contents: read`, no persisted
    checkout credentials) validates, tests, audits, packages and uploads a
    5-file `rustypad-release-bundle` artifact; `publish` (only
    `contents: write`, no checkout) downloads and verifies the bundle locally
    without a token, then creates a draft, verifies it, publishes it and
    re-verifies the four assets as `github-actions[bot]`. Publishing is
    idempotent for an already published matching release and fail-closed on any
    mismatch, foreign author or prerelease. A full "Re-run all jobs" after
    publishing rebuilds the ZIP (new timestamps/hash) and fails closed without
    mutating the release; a `publish`-only rerun with the original artifact is
    a no-op. Tags and published releases are never deleted by the workflow.
- Only official GitHub actions pinned to commit SHAs already vetted in this
  repository may be used; `gh` CLI is preinstalled on GitHub runners. Vetted on
  2026-12-27 against the GitHub API and each action's `action.yml`:
  `actions/checkout` v4.2.2 (`11bd71901bbe5b1630ceea73d27597364c9af683`),
  `actions/cache` v4.2.3 (`5a3ec84eff668545956fd18022155c47e93e2684`),
  `actions/upload-artifact` v7.0.2
  (`cf430e030ddbb5b0abf93d22962f4752f3646cd9`) and
  `actions/download-artifact` v8.0.2
  (`9000827ccba6bdab643e8b6fd33ac0654aef8333`). Do not add third-party actions
  or repository secrets, and do not re-pin without a separate reviewed change.
- `cargo-audit` is pinned to **0.23.0** in CI and the local owner scripts. All
  scripts check the direct binary (`cargo-audit.exe --version` prints
  `cargo-audit 0.23.0`); `cargo audit --version` through Cargo prints
  `cargo-audit-audit 0.23.0`.
- Do not claim binaries are code-signed; they are not.

## 8. Commands and checks

Owner-facing scripts (double-click friendly, safe to rerun, pause on errors):

- `setup.bat` — verify/install prerequisites and pinned `cargo-audit` 0.23.0.
- `run.bat` — build debug and launch rustypad; forwards file arguments.
- `check.bat` — fmt, check, clippy, tests, debug + release build, `cargo audit`
  0.23.0 (fails with a hint to run `setup.bat` if the pinned version is absent).
- `build.bat` — release build.
- `package.bat` — builds `dist\rustypad-<version>-x64.zip`, `.sha256`, icon copy
  and `package-manifest.json` (local build only; verifies ZIP structure).
- `test-addon.bat` — isolated RustyFiles test stand under `dist\test-addon`
  (copied test RustyFiles, separate config, local manifest pointing at local
  ZIP, `RUSTYFILES_MULTI_INSTANCE=1`, isolated `RUSTYPAD_CONFIG_DIR`).
- `test-addon-lifecycle.bat` — owner-guided semi-automated lifecycle verifier
  strictly under `dist\test-addon`: isolated Install → Open → Remove with
  unsaved text → optional standalone Restore → local Update simulation
  (0.1.0 → 0.1.1, same bytes under a newer version label). Writes
  `dist\test-addon\lifecycle-report.json` (`origin: local-simulation`). While
  the kept standalone snapshot is offered in the update phase, press **Not Now
  / Escape** (not Restore/Discard) — see `docs/RELEASE.md`. This is a local
  simulation, not the public HTTPS check.
- `test-recovery-e2e.bat` — automated real-process recovery check (Win32
  `PostMessageW` typing/Enter against `target\release\rustypad.exe` in an
  isolated `%TEMP%` config; requires an interactive Windows desktop; prints
  `E2E_RECOVERY_OK` on success; not part of `check.bat` or CI).
- `addon-check.bat` — local readiness report (docs, ZIP, icon, metadata, entry).

Direct commands (run from the repository root):

```powershell
cargo fmt --all -- --check
cargo check --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --locked
cargo build --release --locked
cargo audit
```

Tests include file-symlink regression tests in `tests/file_io.rs` that need
Developer Mode or an elevated shell on Windows. On a non-admin machine without
Developer Mode they print an explicit `SKIP` and return early (Windows error
1314); when `CI` or `GITHUB_ACTIONS` is set the helper fails the test instead
of skipping, so CI cannot silently pass. Junction, hard-link and `ReplaceFileW`
metadata tests run without that privilege.

For UI changes, launch the app and inspect the rendered result, including real
Mica/Acrylic/HyperGlass views over a known background. For integration changes,
use `test-addon.bat` and never the owner's main RustyFiles settings.

## 9. Order of work for every task

1. Read the current state (`git status`, `docs/PROJECT_STATUS.md`, relevant code).
2. Define the smallest change that satisfies the request without cutting safety.
3. Implement the change.
4. Format, compile, lint, and test it; fix all failures yourself.
5. Review your own diff for data-safety, clarity, and dead code.
6. Update relevant documentation: `docs/PROJECT_STATUS.md`,
   `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `README.md`, `CHANGELOG.md`,
   `docs/ADDON_COMPLIANCE.md`, `THIRD_PARTY_NOTICES.md` as appropriate, and the
   local Git-ignored owner guides (`OWNER_GUIDE.md`, `docs/FIRST_RELEASE.md`,
   `docs/MANUAL_TESTING.md`) on the owner's machine.
7. Make focused local commits (never push).
8. Report to the owner in Russian, separating verified facts from items awaiting
   manual testing/publication.

## 10. Definition of done

A task is done only when:

- The feature works end to end, including error paths relevant to it.
- `cargo fmt --check`, `cargo check`, `cargo clippy -D warnings`, `cargo test`,
  and `cargo build` pass (and release build for a completed stage).
- `cargo audit` has been run for dependency changes or a completed stage.
- Critical new behaviour has automated tests; UI behaviour has manual test steps.
- No document content can leak into logs, settings, or error text.
- Documentation is current and does not overstate what is implemented.
- Local commits exist and `git status` is clean apart from ignored tooling files.
- The owner has a simple way to verify the result.

## 11. Stage status and next steps

Stage **A (Local Add-on Ready)** passed locally in 0.1.0: look.json parsing and
live watching, themes (system/light/dark/Black), semantic palette, real
materials (Solid, Mica, Mica Alt, Acrylic, HyperGlass through pinned `rf-glass`
with fallbacks), fonts/text scaling, English/Russian localization, compatible
CLI, settings outside the add-on folder, local recovery snapshots hardened for
multi-instance use (record-identity cleanup, synced restore handoff, 2 s max
interval, surfaced write/cleanup failures, stale-temp recovery), catalog-shaped
packaging, a two-job least-privilege tag-driven release workflow with pinned
`cargo-audit` 0.23.0 and vetted actions, isolated test stand, lifecycle and
real-process recovery scripts, readiness checker, catalog entry/patch
generation script (the old template files remain only as historical
placeholders required by `addon-check.ps1`), and compliance/submission docs.

Stage **B (Release Ready)** is complete for 0.1.0: the clean-history public
repository `thebefast6239/rustypad` (`main` = 3 commits; tag `v0.1.0` =
`31ceda6`; no owner guides anywhere in history) passed CI (run `52125419364`)
and the two-job release workflow (run `52125424062`, both jobs success);
release `v0.1.0` was published by GitHub Actions on 2026-12-27 with four assets
(ZIP 6,528,740 bytes, SHA-256
`d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`; `.sha256`,
`rustypad-256.png`, `release-metadata.json`) attached by `github-actions[bot]`.
The final catalog entry/patch were generated from that release by the fixed
`scripts/prepare-addon-entry.ps1` (`0635357` CRLF/ZIP hardening + `073a5c4`
single-backslash paths; local `dist\` artifacts, not committed), public HTTPS
install/Open/live look/Remove + recovery restore were verified in an isolated
RustyFiles copy, the upstream catalog tests with the final entry passed 13/13
at `f93bce69` and `c34d2e7c` (earlier 13/13 at `fc08c41`), and a fresh upstream
audit at `fc08c41` found no mandatory adaptation; a fresh check on 2026-12-27
(21:25–21:33 UTC) verified `main` at `b7be8850` with `addons.json` at 25
entries, last `dockplay`, and `docs/addons.md` unchanged since `52ab3c6c`.
Post-tag commits on `main` (`0635357`, `073a5c4`, `2f50c1d`, `d674dd6` and the
uncommitted 0.2.0 working tree) are not in the published 0.1.0 archive; at the
0.1.0 release check local `main` = `2f50c1d` was 3 commits ahead of `origin`
(now `d674dd6`, 4 commits ahead; not pushed).

Stage **C (Submission Ready)** is complete for 0.1.0: PR
[#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) was merged by
maintainer `gelenmedya` on 2026-12-27T21:05:44Z (merge commit `c4f5c954`,
head `f7e915ac`, only `addons.json` +27/-0), and rustypad 0.1.0 is listed in
upstream `addons.json` as a community add-on marked **experimental** (24th of
25 entries at verified `b7be8850`, last `dockplay`; maintainer commit
`471d0a4c` reformatted only whitespace and apostrophe escaping). `rustypad`
remains an independent community project, not an official or approved add-on,
and is not affiliated with or endorsed by the RustyFiles author.
`docs/ADDON_SUBMISSION.md` is kept as the historical 0.1.0 PR record. Still
untested: version-to-version update through a second public release (only a
local same-bytes simulation exists). Remaining manual/unverified items: full
interactive `test-addon-lifecycle.bat`, DPI 125/150%, physical Cyrillic/IME,
forced GPU failure/old-Windows fallback, full appearance-control click-through
and ARM64; binaries are not code-signed.

0.2.0 work is **in progress in the uncommitted working tree** (2026-12-28; base
HEAD `d674dd6`; the version is still `0.1.0`, nothing released/pushed):

- **Done in the working tree — COM file dialogs (block A):** Open/Save As now
  use COM `IFileOpenDialog`/`IFileSaveDialog` (STA thread, owner HWND,
  localized title/filters, initial folder via `SHCreateItemFromParsingName`
  with `\\?\` stripped, Save As name, overwrite prompt, `GetResult`/
  `GetDisplayName`/`CoTaskMemFree`; cancel/error → `None`). RustyFiles' picker
  appears when the user's per-user integration hook is enabled (still not a
  documented add-on API), the modern Windows dialog otherwise. At startup
  `file_dialog::use_default_picker_session` clears inherited
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE` and
  `RUSTYFILES_MULTI_INSTANCE` (leaving `RUSTYFILES_LOOK`). Live checks
  2026-12-28 (isolated config, ignored `.agent/reports/live-dialog-*.png`): 8
  scenarios passed (hook ON Open EN/RU + Save As EN → RustyFiles picker in the
  running session; hook OFF via `RUSTYFILES_WINDOWS_DIALOG=1` Open/Save As and
  `RUSTYFILES_DIALOG_OFF=1` Open → modern Windows `#32770` dialog; isolated
  env vars set → normal RustyFiles session); owner disabled while modal,
  Escape closed, owner re-enabled, app alive; Save As `copy.txt` and overwrite
  prompt on `note.txt` worked; Russian title `Открыть` / filter `Текстовые
  файлы (...)` confirmed. Not yet tested live: RustyFiles not running
  (`--pick`), selecting an existing file in the picker through the picker
  (automated click did not select; manual), real isolated `test-addon.bat`
  stand, full lifecycle. Earlier note that `IFileDialog` was blocked was a
  test-harness artifact.
- **Done in the working tree — save safety (block B):** symbolic links and
  junctions are resolved (`resolve_target`, up to 64 hops) and the target is
  updated in place; existing Windows targets use
  `ReplaceFileW(resolved, temp, null, 0, null, null)` (temp in target folder,
  handle closed; creation time/DACL/ADS/hidden verified locally); new/absent
  targets and non-Windows still use sibling temp + rename. Retargeted links
  are `ConflictKind::Retargeted` (own EN/RU dialog, `Cancel` + `Reload from
  Disk` only, no overwrite); dangling links are kept and saving through one
  creates the target when its folder exists; loops → `SymlinkLoop`; read-only
  target behind a link → `ReadOnly` (logical path); `ReplaceFileW` 2 → conflict
  not `ParentMissing`, 5/32/33 → `PermissionDenied`, 1175/1176/1177 keep the
  temp with explicit EN/RU messages whose temp path is shown without the
  `\\?\`/`\\?\UNC\` prefix (`display_path`) and worded "temporary file" /
  "во временном файле" (no "next to it"/"рядом"). `same_file_path` resolves
  links; existing paths are compared by exact `fs::canonicalize` result
  (on-disk case and long name instead of 8.3 alias; case-sensitive dirs stay
  distinct), one existing/one missing means different, and an
  ASCII-case-insensitive fallback applies only when both paths are missing or
  cannot be canonicalized. Hard links are broken by `ReplaceFileW` (other
  aliases keep old content). EFS/owner/SACL preservation is not claimed;
  link-swap race is best-effort.
- **Checks:** full `check.bat` (`RUSTYPAD_NO_PAUSE=1`) passed on 2026-12-28:
  fmt `--check`, check, clippy `-D warnings`, tests, debug + release builds,
  `cargo audit` 0.23.0 exit 0 (2 allowed unmaintained-crate warnings). Tests:
  **128 passed** (77 unit + 29 `file_io` + 16 `recovery` + 6 `startup`),
  including the new cross-folder symlink test. **8 file-symlink tests skipped
  on this non-admin machine** (Windows error 1314; explicit `SKIP`; they fail
  instead of skipping under `CI`/`GITHUB_ACTIONS`) and still need CI or a
  symlink-capable (Developer Mode/elevated) run; junction/hard-link/
  `ReplaceFileW` metadata tests ran and passed. Independent reviewer verdict:
  APPROVE (no BLOCKER/HIGH/MEDIUM); LOW fixes applied (SAFETY comments on new
  COM unsafe sites, corrected `SaveError` doc, normalized verbatim temp path +
  wording, canonical existing-path comparison, cross-folder symlink test);
  residual risk: symlink tests could not execute locally. `Cargo.lock`
  unchanged, no new crates. Fresh upstream check 2026-12-27 21:48–21:51 UTC:
  `main` identical to `b7be8850`, docs/releases unchanged, no contract change.
- **Still pending:** commit the working tree; bump version/tag/release; catalog
  update tooling (`scripts/prepare-addon-entry.ps1` must replace the existing
  entry instead of appending), new VirusTotal link in the PR, PR title style
  per `docs/addons.md` (e.g. "rustypad in the add-on list is 0.2.0") and rerun
  upstream catalog tests; the planned "Everyday comfort" features (tabs,
  find/replace, line numbers, recent files, font selection, drag and drop,
  larger files); optional `locales`; owner manual checklist items and a real
  version-to-version update from 0.1.0. Maintainer feedback: change the
  version, link, SHA-256 and size in the existing entry and put the new
  VirusTotal link in the pull request.

The autonomous engineering system (**rustypad Agent Team V2**) is configured in
the project and documented in `docs/AGENT_SYSTEM.md`; see also
`docs/UPSTREAM_TRACKING.md` for the last verified upstream state. Readiness
stages remain separate: **Local Add-on Ready** (Stage A, verified automatically)
is not **Release Ready** (Stage B, public repo/CI/tag) or **Submission Ready**
(Stage C, public HTTPS verification/catalog PR).

## 12. Autonomous engineering system (V2, Hub-and-Spoke)

- **Orchestrator** is the default primary agent and Engineering Lead. All
  owner requests and slash commands go through it; it chooses the minimal
  sufficient specialists, controls write authority and reports in Russian.
- **One-level delegation only.** Subagents cannot launch further subagents
  (runtime `experimental.subagent_depth: 1` plus `subagent` permission deny).
- Specialists: `upstream-guardian`, `researcher`, `architect`, `designer`,
  `engineer`, `qa`, `reviewer`, `release`, `docs`. Do not run the whole team
  for small tasks; orchestrator may do small work directly.
- **Multiple Readers, Single Writer.** At most one writer edits the working
  tree at a time unless explicitly isolated (worktrees are not used without a
  concrete need). Reviewer and researcher/architect are read-only. Upstream
  Guardian and Designer have bounded write permissions for their domains only
  and stay read-only unless the orchestrator explicitly assigns exclusive
  scope. QA edits tests only; Engineer edits code/tests/config; Release edits
  CI/scripts/release files; Docs edits documentation and skills facts.
- **Models**: agents omit `model` and inherit the orchestrator/session model.
  Do not hard-code provider/model IDs. Concurrency soft cap is three active
  children (runtime has no hard concurrency setting; do not promise hard token/
  cost limits). Prompt policy is not identical to runtime enforcement; record
  actual mechanisms honestly.
- **Local state**: orchestrator maintains `.agent/state.json`,
  `.agent/current-task.md`, `.agent/reports/` (ignored by Git). State is a hint;
  Git and files are the truth. Recovery between sessions: read `AGENTS.md`,
  `docs/PROJECT_STATUS.md`, relevant tracking docs and `.agent/` state, check
  Git status/HEAD/diff, then continue unfinished work. Do not assume old child
  sessions are still running after Desktop closes.
- **Skills and commands** load on demand; see `.opencode/skills/` and
  `.opencode/commands/`. Do not paste all skills into every task; keep facts
  accurate.
- **System changes** to agents, permissions, orchestration or prompts require
  a separate owner-approved task; ordinary maintenance may update verified
  facts/links in skills and docs.

## 13. Upstream-First and API Verification (mandatory)

- **Upstream-First Policy.** Before significant integration, UI, theme,
  material, GPUI, HyperGlass, CLI, packaging, dependency, release or catalog
  work, trigger a relevant fresh upstream check through `upstream-guardian`.
  `/addon`, `/sync-upstream` and `/release` always require a fresh check. Do
  not re-research the whole RustyFiles repository for tiny unrelated tasks
  when saved `docs/UPSTREAM_TRACKING.md` facts are still applicable and for the
  relevant version.
- Source priority:
  - Publication rules: `docs/addons.md` → current `addons.json` schema →
    official maintainer instructions → compatible add-ons.
  - Real behavior: source of the relevant RustyFiles version → real testing →
    that version's docs → compatible examples.
  - Dependency APIs: exact used-version source/local Cargo registry/git
    checkout → that version's docs → official examples → model knowledge only
    as a hint.
- Distinguish latest upstream `main`, latest stable release, installed version,
  tested version and pinned dependency. Never assume latest `main` matches the
  installed/tested RustyFiles or rustypad's pinned dependencies.
- If upstream is unreachable: do not claim freshness, keep the last verified
  state/date, record the limitation, and continue safe local work when possible.
- **API Verification Before Coding.** Before using a new or changed API verify
  existence, exact signature/types, version in `Cargo.lock`, enabled Cargo
  features, platform limits, official examples and lock compatibility. Do not
  invent APIs; do not update dependencies just to use a newer method. Record
  verified sources for significant technical decisions.

## 14. Quality Gates and repair loop

Use proportionally: Gate 0 Baseline (Git/HEAD, protect other changes, scope +
acceptance criteria); Gate 1 Upstream (fresh relevant check); Gate 2 API
(existence/signature/version/features verified); Gate 3 Implementation (real
behavior, no fake buttons/stubs, errors handled, scope respected); Gate 4
Automated Verification (fmt/check/clippy/tests/build/release/audit; scripts
when applicable); Gate 5 Independent Review (Reviewer reads real diff; BLOCKER/
HIGH fixed; mandatory for data-safety, integration, UI or substantial changes);
Gate 6 Documentation (docs match code; tracking/status updated; manual
checklist); Gate 7 Owner Handoff (build ready, local commit, simple run path,
honest limitations; manual checks stay owner's).

On failure: classify, find root cause, assign fixer, fix, re-run relevant
checks, re-review when needed. Max three consecutive failed attempts for one
root cause; then stop, involve Researcher/Architect, change approach or record
a blocker. Never disable checks, weaken tests, hide warnings or invent evidence.

## 15. Agent permissions and external publication limits

- Real OpenCode permissions/policies in `opencode.jsonc` and agent frontmatter
  are tuned for **maximum autonomy without `ask` prompts**: `read *`
  (overrides OpenCode's base `.env` ask rules), `shell *` (including Windows
  PowerShell), `external_directory *`, `webfetch` and `websearch` are allow.
  Ordinary reads, edits in each role's scope, local commands, Cargo, tests,
  builds, network research and local Git operate without confirmation. Agents
  still never read secrets unnecessarily or expose document text/secrets.
- Role restrictions stay real: subagents deny `subagent` (one-level
  delegation; orchestrator allows only the nine specialist IDs);
  `researcher`, `architect`, `reviewer` keep `edit * deny`; `qa` only
  `tests/**`; `engineer`/`release`/`docs` keep bounded edit paths;
  `upstream-guardian`/`designer` keep bounded edit paths and default
  read-only behavior; custom agents deny `execute` (Code Mode) and
  browser/media tools; orchestrator edit denies `.env*`, `.pem`, `.key`,
  `.git/**`.
- `policies` (35 hard denies) fail closed without prompts for direct
  publication/remote mutation (`git push`, `gh`, `cargo publish`, `git remote`
  mutations, `git send-email`/`request-pull`), destructive git/history
  commands (`git reset --hard`, `git clean`, `git filter-branch`, `git reflog
  expire`), destructive filesystem/system commands (`Remove-Item -Recurse`,
  `rm -rf`/`rm -fr`, `rd`/`rmdir /s`, `diskpart`, shutdown/restart/stop,
  registry delete/add) and shell HTTP clients (`curl`, `wget`,
  `Invoke-RestMethod`/`Invoke-WebRequest`) as a publication-bypass guard.
  Network research uses allowed `webfetch`/`websearch`; Cargo/Git network
  operations use allowed shell.
- These mechanisms are **not a complete sandbox** (shell now runs arbitrary
  non-denied local commands without prompts with the user's authority; scripts,
  APIs or unanticipated syntax can bypass command patterns; policies cover
  direct commands and permission checks). Never bypass them; the owner alone
  performs external publication. If the runtime cannot technically enforce an
  operation, document the limitation rather than claiming a guarantee.
