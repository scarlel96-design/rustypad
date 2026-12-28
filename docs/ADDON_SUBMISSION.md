# Submitting rustypad to the RustyFiles add-on list (historical record)

> **Historical — merged and listed (0.1.0).** PR
> [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) was merged by
> maintainer `gelenmedya` on 2026-12-27T21:05:44Z (merge commit
> `c4f5c9542496a844658bcefc757f35142ab2d3de`; head `f7e915ac`; only
> `addons.json`, +27/-0). `rustypad` 0.1.0 is listed in upstream `addons.json`
> as a community add-on marked **experimental** (24th of 25 entries at verified
> `main` `b7be8850` and byte-identical `addons.json` at the 2026-12-28 audit
> `fc23e843`, last `dockplay`). Maintainer commit `471d0a4c` reformatted only
> whitespace (6→2 spaces) and wrote `'` instead of `\u0027`; parsed JSON of the
> entry equals the generated entry. The material from "PR title (historical)"
> onward is the historical 0.1.0 record, not a pending submission. For the
> **0.1.1 — Fixes and integration** update see "0.1.1 catalog update (pending)"
> above the historical PR body.

This page contains the historical **0.1.0** submission material for a pull
request to [`gelenmedya/rustyfiles`](https://github.com/gelenmedya/rustyfiles)
and the **0.1.1** update draft. The 0.1.0 links/values below were verified
against the public release and upstream `main`: fresh upstream audit at
`fc08c41` (2026-12-27), catalog patch/tests at `f93bce69` and `c34d2e7c`, PR
merged 2026-12-27T21:05:44Z, post-merge check at `b7be8850`.

## 0.1.1 catalog update (pending; release candidate committed locally, not published)

Status 2026-12-28: **0.1.1 — Fixes and integration** is a release candidate
committed locally on `main` (version 0.1.1 in `Cargo.toml`, `Cargo.lock` root
and `assets/windows/rustypad.rc`; base commit `50229b4` plus local 0.1.1
review/release commits; local `main` ahead of `origin/main` (`31ceda6`) by the
post-0.1.0 local commits; nothing pushed, tagged, released or catalogued).
Independent review history: round 1 on base `50229b4` **APPROVE WITH FIXES**
(no BLOCKER/HIGH; MEDIUM retarget-to-missing-target bug, MEDIUM stale
0.1.0/0.2.0 version/docs, LOW/NIT items); round 2 on the full candidate
**APPROVE WITH FIXES** (no BLOCKER/HIGH; documentation/wording findings plus
optional LOW fingerprint hardening); all findings addressed and final delta
re-review confirmed before the local commit; no broader approval is claimed.
The RustyFiles catalog still lists 0.1.0.

Maintainer requirements carried over from PR #7018 (complete discussion: 3
comments, 0 reviews, no follow-up after merge):
- Change the existing `rustypad` entry in `addons.json` **in place**: new
  `version`, release URL, SHA-256 and size (do **not** append a duplicate).
  Preserve other fields (`author`, `by`, `experimental`, `source`, `summary`,
  `description`, `usage`, `locales`) and unrelated entries/formatting.
- Include a **new VirusTotal scan link** for the new ZIP in the PR; the owner
  uploads the published ZIP to VirusTotal and supplies the link (the script
  does not create one). `docs/addons.md` (unchanged since `52ab3c6c`; 169
  lines, SHA-256 `6A2FBFCAB3E8F999A7EA52772FCC31699C638206C9E37D0DD1B43874F5616517`)
  requires source review + CI ZIP SHA-256 + VirusTotal scan before an update.
- PR title in the `docs/addons.md` style: **`rustypad in the add-on list is 0.1.1`**.
  Change only `addons.json` in the PR.
- Save safety requested for the next release is implemented: symlink/junction
  resolution with target update, `ReplaceFileW` for existing Windows files
  preserving creation time, DACL, ADS, hidden and system attributes (single
  preservation test `windows_replace_preserves_hidden_ads_acl_and_creation_time`),
  retarget conflict including retarget to a missing target/directory (unit and
  integration tests cover the pure retarget logic; 11 file-symlink test bodies
  are skipped locally and run in CI), localized link-loop errors, and the Save
  As retarget race error `save_as_retargeted_message` (EN/RU strings and pure
  retarget logic tested; the app branch is code-inspected only and the race is
  not automated).
- RustyFiles-style COM Open/Save picker (optional per-user hook, not a
  documented add-on API) with standard modern Windows dialog fallback and
  localized dialog-failure error is implemented in 0.1.1. No
  Settings/default-editor integration is claimed: RustyFiles has no generic
  add-on settings/editor contract (`has_settings("rustypad") == false`); the
  existing Settings → System → Tools → Text editor (F4) path is a manual
  workaround only (installed copies via `current` junction; multi-select opens
  only the first file).
- No registry, network/telemetry, autostart or association changes; `look.json`
  live following is preserved; `uninstall` remains unnecessary.

**Script workflow (rewritten for 0.1.1; real run pending the real release):**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\prepare-addon-entry.ps1
```

The script fetches the latest upstream `addons.json`, requires exactly one
`rustypad` entry, replaces it in place (updating `version`, `files.x64`
`url`/`sha256`/`size`, and small release-based `icon`/`screenshots` tag URLs
when they match the repository's release layout), keeps unrelated
entries/formatting/key order/extra fields, checks parsed semantics and byte
identity outside the entry, writes `dist\addons-entry.json` (exact updated
entry), `dist\addons.json.new` and `dist\addons.patch`, validates that patch
lines stay inside the entry and that `git apply --check`/`git apply` produce
byte-identical output, and fails on missing/duplicate entry or unchanged
catalog. All public release provenance checks remain (author/uploader
`github-actions[bot]`, asset URLs, `release-metadata.json`
`origin: github-actions`, downloaded ZIP size/SHA-256, `.sha256`, exact four
ZIP root names + MZ header, 256×256 icon). `-UpstreamAddonsPath` exists only
for offline patch-generation verification; real provenance still requires the
public release.

**Offline test of the rewrite (mock values against the audit `addons.json`):**
**93 PASS / 0 FAIL across 7 scenarios** under Windows PowerShell 5.1 and
PowerShell 7.7.1 — valid in-place update with count/index/other entries/byte
identity/patch apply; missing entry fails; duplicate fails; extra
fields/locale/arm64 preserved; already up to date fails; malformed JSON fails;
temp artifacts cleaned; no fake data left in `dist`. The real network run
against an actual `v0.1.1` release has **not** been done; the existing
`dist\addons-entry.json`, `dist\addons.patch`, `dist\addons.json.new` are the
stale 0.1.0 artifacts and must not be used. Local package values
(`dist\rustypad-0.1.1-x64.zip`, 6,579,007 bytes, SHA-256
`07595d8175e88413dd02688d95125ce7c220bc694c51a028ac467ca47f7f9967`) are
**local-only** and never go into the catalog.

**Local verification status for the PR's "Tried" section (2026-12-28):** full
`check.bat` passed; `cargo test` reports **138 passed**; **127 tests actually
executed** = 81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`; **11
file-symlink test bodies skipped locally** on this non-admin machine (Windows
error 1314; explicit `SKIP`; the helper panics and fails the test instead of
skipping under `CI`/`GITHUB_ACTIONS`; the public CI run on the pushed commit is
expected to execute them — do not claim they passed locally); junction
retarget, hard-link and the single `ReplaceFileW` preservation test
(`windows_replace_preserves_hidden_ads_acl_and_creation_time`, hidden + system
plus DACL/ADS/creation time) passed; `test-recovery-e2e.bat`
8/8; live dialog matrix (hook ON/OFF, EN/RU, Save As new/overwrite, open
existing file by row, Cancel/focus, Unicode+spaces, recovery during dialog,
isolated-env picker-only process); isolated stand verified public 0.1.0
install, **local simulation** update to the local 0.1.1 ZIP (settings/recovery
preserved), Remove with unsaved text, standalone restore/save and look follow
after update; a **real public** 0.1.0 → 0.1.1 update is still untested.
Independent review: round 1 on base `50229b4` **APPROVE WITH FIXES** (no
BLOCKER/HIGH; MEDIUM retarget-to-missing-target bug, MEDIUM stale 0.1.0/0.2.0
version/docs, LOW/NIT items); round 2 on the full candidate **APPROVE WITH
FIXES** (no BLOCKER/HIGH; documentation/wording findings plus optional LOW
fingerprint hardening); all findings addressed and final delta re-review
confirmed before the local commit; no broader approval is claimed. Upstream
audit 2026-12-28 (`main` `fc23e843`, "rustyfiles 1.3.5-beta.3", 15 commits
since `b7be8850`, zero net `.rs` changes, `docs/addons.md`/`addons.json`
unchanged, no mandatory adaptation).

**PR description draft (English; replace `<placeholder>` values only after
release):**

```markdown
## rustypad 0.1.1 — Fixes and integration

Updates the existing `rustypad` entry in the add-on list from 0.1.0 to 0.1.1
(version, release URL, SHA-256, size; only that entry changes).

- Source: https://github.com/thebefast6239/rustypad
- License: MIT
- Version: 0.1.1
- CI run (commit on main): <CI_RUN_URL>
- Release run that built and published the package: <RELEASE_RUN_URL>
- Release: https://github.com/thebefast6239/rustypad/releases/tag/v0.1.1
- ZIP: https://github.com/thebefast6239/rustypad/releases/download/v0.1.1/rustypad-0.1.1-x64.zip
- SHA-256 / size: <from release-metadata.json>
- VirusTotal scan of the published ZIP: <VIRUSTOTAL_SCAN_URL>
- `addons.json` change: replace the existing `rustypad` entry in place
  (version, `files.x64.url`, `sha256`, `size`); all other entries and fields
  unchanged.

### What changed since 0.1.0

- **Save safety (maintainer request):** saving resolves symbolic links and
  directory junctions and updates the target in place (the link is never
  replaced). Existing Windows files are replaced with `ReplaceFileW`, preserving
  creation time, DACL, alternate data streams, hidden and system attributes
  (single Windows preservation test
  `windows_replace_preserves_hidden_ads_acl_and_creation_time`). New/absent
  targets still use sibling temp + rename. A retargeted link — including to a
  missing target or a directory — is reported as a conflict (Cancel / Reload
  from Disk only); reading a link loop and a Save As retarget race show
  localized errors (the Save As retarget race strings and pure retarget logic
  are tested; that race itself is not automated). Hard links are broken by
  `ReplaceFileW`; EFS/encryption/compression/owner/SACL preservation is not
  claimed; link-swap/external-change/absent-target races and kept-temp ACL
  inheritance are documented limits.
- **COM file dialogs and optional RustyFiles picker:** Open/Save As use COM
  `IFileOpenDialog`/`IFileSaveDialog` (STA thread, owner window, localized
  title/filters, initial folder/name, overwrite prompt). RustyFiles' per-user
  picker hook intercepts them when enabled (not a documented add-on API); the
  modern standard Windows dialog appears otherwise. Dialog failures show a
  localized error; Cancel stays normal. rustypad does not modify its
  environment (`RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_INSTANCE`,
  `RUSTYFILES_MULTI_INSTANCE`, `RUSTYFILES_LOOK` untouched).
- No registry/association/autostart/network/telemetry changes; `look.json`
  live following unchanged; `uninstall` still not needed; binaries remain
  unsigned.
- Not implemented: RustyFiles Settings page / "Use rustypad as the default text
  editor" toggle (the add-on contract has no generic settings/editor
  registration; existing `text_editor_path` manual workaround has limitations);
  tabs/find-replace/line numbers and other 0.2.0 features are not in 0.1.1.

### Tried

- 2026-12-28 local Windows 11 Pro x64 (NT 10.0.26300) checks: full `check.bat`
  passed; `cargo test` reports 138 passed, of which 127 tests actually executed
  = 81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`; 11 file-symlink test
  bodies skipped locally (non-admin, Windows error 1314; they fail instead of
  skipping in CI; not counted as verified); junction retarget, hard-link and
  the single `ReplaceFileW` preservation test
  (`windows_replace_preserves_hidden_ads_acl_and_creation_time`)
  passed; `test-recovery-e2e.bat` 8/8.
- Live file-dialog checks in isolated configs: picker when the RustyFiles hook
  is enabled (Open EN/RU, Save As EN, overwrite prompt, existing file
  selection, Cancel/focus, Unicode+spaces, recovery during an open dialog) and
  the standard Windows dialog when disabled (`RUSTYFILES_WINDOWS_DIALOG=1`,
  `RUSTYFILES_DIALOG_OFF=1`); isolated env group opens a picker-only RustyFiles
  process using the isolated config without touching normal sessions.
- Isolated RustyFiles stand: public 0.1.0 install via HTTPS entry; local
  manifest update simulation 0.1.0 → 0.1.1 using the local ZIP preserved
  settings and recovery; Remove with unsaved text; standalone 0.1.1 restore,
  Unicode/space save and `look.json` live follow.
- Upstream audit at `gelenmedya/rustyfiles` `fc23e843`: `docs/addons.md` and
  `addons.json` unchanged; no mandatory adaptation; `prepare-addon-entry.ps1`
  rewrite offline-tested (93 PASS / 0 FAIL, 7 scenarios, PS 5.1 + 7.7.1).
- Public CI on this commit and the tag-triggered release (both jobs, 4 assets
  by `github-actions[bot]`) must be green before this PR is opened; confirm
  the file-symlink tests ran there.

### Not tried

- A real public 0.1.0 → 0.1.1 update through two public releases (only local
  simulations); version-to-version update verification after release.
- Full interactive `test-addon-lifecycle.bat` owner-click flow (automation
  covered equivalent steps).
- RustyFiles hook available but its helper unavailable (source-verified DLL
  fallback); an injected COM failure dialog; standard Windows dialog
  Unicode/spaces path separately.
- DPI 125%/150% display scaling, physical Cyrillic/IME keyboard, every
  RustyFiles appearance control individually, forced GPU failure/old Windows
  fallback, ARM64.
- Binaries are not code-signed.
```

**Checklist for the 0.1.1 catalog update (not done yet):**
- [x] Version 0.1.1 in `Cargo.toml`, `Cargo.lock` root and `assets/windows/rustypad.rc`; COM dialogs/picker, save safety and review fixes committed locally on `main`; tests updated (`cargo test` reports 138 passed; 127 tests actually executed = 81 unit + 24 `file_io` + 16 `recovery` + 6 `startup`; 11 symlink bodies skipped locally); independent review round 1 and round 2 **APPROVE WITH FIXES** (no BLOCKER/HIGH), findings addressed, final delta re-review confirmed.
- [x] `scripts/prepare-addon-entry.ps1` rewritten to replace the existing entry in place; offline-tested 93/0 (7 scenarios, PS 5.1 + 7.7.1).
- [x] `docs/ADDON_SUBMISSION.md` 0.1.1 draft with VirusTotal placeholder; `OWNER_GUIDE.md` Russian steps drafted.
- [ ] Owner pushes `main`; CI green on the pushed commit (confirm the file-symlink tests run instead of skipping).
- [ ] Owner pushes tag `v0.1.1`; verify the tag-triggered workflow (both jobs, 4 assets by `github-actions[bot]`, title "rustypad 0.1.1", `release-metadata.json` hash/size).
- [ ] Owner uploads the published ZIP to VirusTotal and supplies the new link; real network run of `prepare-addon-entry.ps1` against the public release; inspect replaced entry/patch and `git apply --check` against latest upstream `main`.
- [ ] Rerun upstream `cargo test -p rf-app --lib addons_page --locked` (+ `who_made_an_addon`) with the updated entry in a separate clone.
- [ ] Replace `<CI_RUN_URL>`, `<RELEASE_RUN_URL>`, SHA-256/size and `<VIRUSTOTAL_SCAN_URL>` in the draft; submit PR titled `rustypad in the add-on list is 0.1.1` changing only `addons.json`.
- [ ] After release, verify a real public 0.1.0 → 0.1.1 update in an isolated stand.

## PR title (historical 0.1.0, merged as PR #7018)

```text
rustypad joins the add-on list
```

## PR body (English, historical — the merged PR #7018 description)

```markdown
## What it is

rustypad is an independent, MIT-licensed, native plain-text editor for Windows
x64 and a community add-on for RustyFiles. It opens, edits and saves UTF-8 text
(with or without BOM, CRLF/LF preserved), refuses binary/UTF-16/UTF-32/invalid
UTF-8/oversized files untouched, saves atomically with external-change checks,
and keeps the interface small and quiet.

- Source: https://github.com/thebefast6239/rustypad
- License: MIT
- Version: 0.1.0
- CI run: https://github.com/thebefast6239/rustypad/actions/runs/52125419364
- Release run that built and published the package:
  https://github.com/thebefast6239/rustypad/actions/runs/52125424062
- Release: https://github.com/thebefast6239/rustypad/releases/tag/v0.1.0
- Release assets:
  - https://github.com/thebefast6239/rustypad/releases/download/v0.1.0/rustypad-0.1.0-x64.zip
  - https://github.com/thebefast6239/rustypad/releases/download/v0.1.0/rustypad-0.1.0-x64.zip.sha256
  - https://github.com/thebefast6239/rustypad/releases/download/v0.1.0/rustypad-256.png
  - https://github.com/thebefast6239/rustypad/releases/download/v0.1.0/release-metadata.json
- Icon: https://github.com/thebefast6239/rustypad/releases/download/v0.1.0/rustypad-256.png
- Screenshots:
  - https://raw.githubusercontent.com/thebefast6239/rustypad/v0.1.0/docs/screenshots/rustypad-light.png
  - https://raw.githubusercontent.com/thebefast6239/rustypad/v0.1.0/docs/screenshots/rustypad-dark.png
  - https://raw.githubusercontent.com/thebefast6239/rustypad/v0.1.0/docs/screenshots/rustypad-black.png
  - https://raw.githubusercontent.com/thebefast6239/rustypad/v0.1.0/docs/screenshots/rustypad-glass.png

## Following look.json

rustypad reads `RUSTYFILES_LOOK` (or `look.json` two folders above its program
folder) at startup and watches the same path while running with a small
byte-comparing poll (500 ms), so atomic replacements are noticed. It applies
live without losing the document, undo history, selection or cursor:

- theme `light`/`dark`/`black` and all 16 semantic colours, including
  `#RRGGBBAA` alpha composed over opaque grounds for Solid/Black and kept over
  materials;
- accent, interface font (installed-font fallback; monospace editor font kept),
  `text_percent` (87/93/100/112/125), language (English and Russian; other
  languages fall back to English);
- material: Solid, Mica, Mica Alt, Acrylic (real DWM system backdrops on Windows
  11 22H2+, Solid fallback below) and HyperGlass through RustyFiles' own
  `rf-glass` crate as a pinned git dependency (`d8a815d...`). HyperGlass keeps
  Mica while starting, switches the GPUI window transparent when running, and
  falls back to Acrylic (or Solid where unavailable) if it fails. Black is
  always opaque Solid. `frost`, `tint`, `refraction`, `saturation` go to
  `rf-glass::set_look`; `surface` controls the app's own washes with RustyFiles'
  `glass_washes` formula.
- A small vendored copy of `gpui_renderer_d3d11` 0.3.0 with the one-line
  `CreateTargetForHwnd(hwnd, true)` change (Apache-2.0, documented) makes the
  official GPUI 0.3.0 target topmost so `rf-glass` can compose behind it; this
  mirrors the change in RustyFiles' `rf-gpui` fork.

Appearance priority: explicit local theme override (Settings → Follow
RustyFiles is the default) > `look.json` > `--theme`/`--lang` > Windows system
> built-in defaults matching RustyFiles. Old 0.1.0 settings never block
following; rustypad never writes `look.json`.

## CLI

Accepts `--theme system|light|dark|black`, `--lang <code|system>`, `--open
<path>`, `--`, and one positional file path (spaces/Unicode/Cyrillic/relative
work). Unknown flags are ignored quietly; an unknown `--flag value` consumes the
next non-flag word so future flag values are not mistaken for files. No
uninstall argument is needed (see below).

## Network activity and system changes

- rustypad itself sends **nothing** over the network: no HTTP client, no
  telemetry, no analytics, ads, accounts, update check or self-updater. The
  package is unsigned.
- Filesystem: reads the opened document, settings, `look.json`, and recovery
  snapshots; writes settings in `%APPDATA%\rustypad\settings.json`, recovery
  snapshots of unsaved text in `%LOCALAPPDATA%\rustypad\recovery`, and the
  document on save via atomic temp file + rename.
- Registry/system: only read-only lookups (DWM accent, Windows build, UI
  language). No registry writes, no startup entries, no services, scheduled
  tasks, file associations, admin rights or firewall changes. Nothing is written
  inside the versioned add-on folder.
- No `uninstall` field: rustypad changes nothing outside its own folder and its
  settings/recovery data, so `docs/addons.md` rule 5 does not require one. If
  RustyFiles ends a running rustypad during Update/Remove with unsaved text, the
  local recovery snapshot survives and is offered on the next start in a new
  untitled document.

## Package

`rustypad-0.1.0-x64.zip` is built by this repository's public
`.github/workflows/release.yml` from tag `v0.1.0` (commit
`31ceda69c7421c6b0afc4ea72879722973427ca8` on `main`) and attached to the
release by `github-actions[bot]`. The workflow has two jobs: read-only `build`
(checks, tests, pinned `cargo-audit` 0.23.0, package, 5-file bundle artifact)
and write-only `publish` (local bundle verification without a token, draft
verify → publish → post-publish verify). Exactly four assets are attached:
`rustypad-0.1.0-x64.zip` (6,528,740 bytes, SHA-256
`d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`),
`rustypad-0.1.0-x64.zip.sha256`, `rustypad-256.png` and
`release-metadata.json`. `rustypad.exe`, `README.md`, `LICENSE` and
`THIRD_PARTY_NOTICES.md` are at the ZIP root (no nested or extra files). No
ARM64 package is claimed.

The `addons.json` change appends one entry for `rustypad` after the current
last entry (`rusty-rdc` at the time of writing, upstream `main` `f93bce69` /
`c34d2e7c`) with the pinned ZIP URL, SHA-256 and size above, English
`summary`/`description`/`usage`, the icon URL and four raw tag screenshot URLs.
The optional `locales` map is not used in this entry (English fallback applies;
the app's own UI is already English + Russian).

## Tried

Tested on Windows 11 Pro x64 (NT 10.0.26300) with real GPU (NVIDIA RTX 3060):
- Public GitHub Actions on the clean-history repository (`main` = 3 commits):
  CI run `52125419364` (push `main`, `31ceda6`) **success**; Release run
  `52125424062` (tag `v0.1.0`, `31ceda6`) **both jobs success** (read-only
  `build` and write-only `publish`). Release `v0.1.0` was published on
  2026-12-27 by `github-actions[bot]` with exactly the four assets above; asset
  names/sizes/digests/URLs and release metadata were re-verified.
- Installed the **public release** through real RustyFiles Settings → Add-ons
  in an isolated copy of installed RustyFiles `1.3.5-nightly.20261225.g71619f2`
  (separate `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_MULTI_INSTANCE=1`, isolated
  `RUSTYPAD_CONFIG_DIR`; main RustyFiles untouched):
  - RustyFiles downloaded the ZIP from the public HTTPS release, checked its
    SHA-256 against the entry and fetched the logo; the card showed
    `Community · thebefast6239`, `Experimental`, Windows, "Installed 0.1.0",
    four screenshots and "v0.1.0 MIT 6.5 MB";
  - installed files were exactly `rustypad.exe`, `README.md`, `LICENSE`,
    `THIRD_PARTY_NOTICES.md`, with `installed.json`
    `{"version":"0.1.0","exe":"rustypad.exe"}`;
  - Open launched the installed exe with `rustypad.exe --theme system --lang
    system` and `RUSTYFILES_LOOK`; with a dark `look.json` (theme dark, material
    mica, accent `#4CC2FF`), English UI, typing `Public HTTPS release check:
    unsaved text ✓` produced title `*Untitled - rustypad`, Modified status and a
    UTF-8 recovery snapshot;
  - live follow: changing isolated `look.json` dark/mica → light/solid →
    dark/mica switched the running app live within ~1 s each time, preserving
    the unsaved text;
  - Remove while rustypad had unsaved text: RustyFiles waited/terminated
    rustypad (window gone ~5 s) and the UI returned to `Install`; the recovery
    snapshot survived outside the add-on folder (two runtime-locked files,
    `rustypad.exe` and `THIRD_PARTY_NOTICES.md`, remained in the add-on folder
    on disk after remove because the process was exiting — upstream timing
    nuance, no data-safety issue);
  - standalone relaunch with the isolated `RUSTYPAD_CONFIG_DIR` offered "Unsaved
    text recovered"; Enter/Restore restored the exact text as a new modified
    untitled document (new-PID snapshot written before the old source snapshot
    was removed).
- Earlier local-manifest isolated runs additionally covered Light/Dark/Black,
  accent colour, text size 100→125%, Mica→Solid→HyperGlass and Acrylic,
  Russian live switch, custom font/palette/HyperGlass parameters via look.json
  replacement, and a local same-bytes 0.1.0→0.1.1 manifest update simulation.
- Data protection: atomic saves with external-change checks; local recovery
  snapshots of unsaved text in `%LOCALAPPDATA%\rustypad\recovery` with a 900 ms
  trailing debounce plus a 2 s maximum interval during continuous typing,
  synchronous flush before unsaved prompts, identity-checked single-record
  cleanup (never folder-wide deletion; multiple rustypad instances are safe),
  restore handoff that writes+flushes the restored document's new snapshot
  before removing the offered source, and visible warnings for write/cleanup
  failures.
- `cargo audit` (pinned `cargo-audit` 0.23.0 in CI and local scripts): no known
  vulnerabilities; two allowed unmaintained transitive crate warnings with no
  fixed upgrades (`paste 1.0.15`, `ttf-parser 0.25.1`).
- Automated tests: `cargo fmt --all -- --check`, `cargo check --all-targets
  --locked`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test
  --locked` (**115 passed**: 75 unit + 18 `file_io` + 16 `recovery` + 6
  `startup`), `cargo build --release --locked`, `cargo audit` all pass locally
  and in public CI.
- Local real-process recovery check (`test-recovery-e2e.bat`, Win32 window
  messages, isolated temp config): 8/8 passed twice on 2026-12-27
  (`E2E_RECOVERY_OK`) — continuous typing snapshot, forced kill keeps it,
  Restore handoff removes source after writing the new snapshot, kill right
  after Restore keeps the new snapshot, second restore works.
- Upstream catalog tests: in separate shallow clones of `gelenmedya/rustyfiles`
  `main` at `f93bce69c831abe3babf22aa9fc613f9701aeb69` and
  `c34d2e7cd7660bb8c5479c327942f16b53989e3c` with the final entry applied to
  `addons.json` (the only changed file; 23 existing entries unchanged, 24
  total), `cargo test -p rf-app --lib addons_page --locked`: **13 passed,
  0 failed, 0 ignored** (2889 filtered out at `f93bce69`; 2892 at `c34d2e7c`),
  and `cargo test -p rf-app --lib who_made_an_addon --locked`: 1 passed
  (warnings were pre-existing upstream only). An earlier wording revision also
  passed 13/13 at `fc08c41` (historical). These are the generic
  catalog/list/search/logo/locale tests; they do not assert the
  rustypad-specific URL/SHA-256/size.
- Fresh upstream check at `fc08c41` (2026-12-27): no mandatory adaptation for
  rustypad 0.1.0; `docs/addons.md` only added the optional `locales` map;
  `look.json` v1 and the launch/remove/update contract are unchanged. Upstream
  `main` then advanced to `f93bce69` and `c34d2e7c`; upstream `addons.json` was
  unchanged between them (23 entries, last `rusty-rdc`), and no full audit of
  other upstream changes after `fc08c41` was repeated.

## Not tried

- Version-to-version update through a second public release (the Update path
  was verified only with the local same-bytes 0.1.0→0.1.1 manifest simulation
  in an isolated copy; upstream Update does not stop a running old generic
  add-on).
- Full interactive `test-addon-lifecycle.bat` flow (script AST/helper checks
  and the timeout smoke path were validated locally; the owner-click flow has
  not been run end to end).
- DPI scaling 125%/150% manual display check (layout was tested at 87–125%
  `text_percent` at 100% DPI).
- Physical Cyrillic keyboard/IME and clipboard manual check (automated
  character messages covered ASCII and a Unicode ✓ marker; code path unchanged
  from the MVP).
- Forced GPU failure / old Windows (pre-22H2 or Windows 10) material fallback
  at runtime (fallback logic is unit-tested only; this was tested on Windows 11
  26300 with RTX 3060).
- Full manual click-through of every RustyFiles appearance control (font
  dropdown, custom colours, each HyperGlass slider); some fields were verified
  through look.json replacement instead.
- ARM64 build.
- Not code-signed (unsigned binaries).
```

## Catalog entry and minimal patch (historical 0.1.0 artifacts — stale for 0.1.1)

Final 0.1.0 deliverables were generated by the script into gitignored `dist\`
and were **not committed**; the authoritative copies live on the owner's
machine. The patch below was merged by PR #7018 (merge commit `c4f5c954`); the
maintainer then reformatted only whitespace/apostrophes in `471d0a4c`. Current
upstream `main` `fc23e843`/`b7be8850` has `rustypad` at index 23 of 25 entries
(last `dockplay`). **These 0.1.0 artifacts are stale for 0.1.1 and must not be
reused**; for 0.1.1 the existing entry is replaced in place by the rewritten
`prepare-addon-entry.ps1` (offline-tested; real release pending). The
following records the historical 0.1.0 generation:

- `scripts\prepare-addon-entry.ps1` (fixed in `0635357` for CRLF safety and
  ZIP/MZ checks, and in `073a5c4` for single backslashes in `description`/
  `usage` paths) was run against the public release with plain invocation
  (`powershell -NoProfile -ExecutionPolicy Bypass -File
  scripts\prepare-addon-entry.ps1`, exit 0) and produced deterministic
  artifacts:
  - `dist\addons-entry.json` — 2,699 B, SHA-256
    `f13bddbcd1a7f473571539ddb33a8fff1da22211994b07f89765ae621a183e1f`
  - `dist\addons.patch` — 3,165 B, SHA-256
    `ac9c4f8ae346d64496a8d245d79a4e0f60683547397e89df5bee605d5c9ac235`
    (38 lines, hunk `@@ -789,6 +789,33 @@`, 27 added data lines, 0 removed)
  - `dist\addons.json.new` — 90,073 B, SHA-256
    `b7f6379a9cfeb92a2e3920497214e9a5a99042f53590fcc8bd0df4a2c70f2b06`
    (24 entries: 23 upstream unchanged + `rustypad` appended last)
  - Entry `description`/`usage` parsed values use single backslashes:
    `%APPDATA%\rustypad`, `%LOCALAPPDATA%\rustypad`,
    `%APPDATA%\rustypad\settings.json` (raw JSON uses normal `\\` escapes).
- Upstream `addons.json` at `f93bce69` and `c34d2e7c` (unchanged between them):
  87,291 B, SHA-256
  `7f206557a68f923ef120d23504b9e3f471639640fa93ce953735426fb2d8c639`,
  23 entries, last `rusty-rdc` (new since the `fc08c41` audit: `mrpicker` and
  `rusty-rdc`). The patch appends `rustypad` as entry 24 after `rusty-rdc`;
  `git apply --check` and `git apply` in temporary clones both exit 0 and the
  result is byte-identical to `dist\addons.json.new` at both `f93bce69` and
  `c34d2e7c`; the old 23 entries are unchanged. (`c34d2e7c` also had 10
  non-catalog changed files in `rf-app`, `rf-linux`, `rf-ui` and `rf-win`; they
  were not audited in detail.)
- Entry values: `id`/`name` `rustypad`, `version` `0.1.0`, `license` `MIT`, `by`
  `community`, `author` `thebefast6239`, `experimental` `true`, `source`
  `https://github.com/thebefast6239/rustypad`, `files.x64` = release ZIP URL,
  SHA-256 `d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd`
  and size `6528740`, `icon` = release `rustypad-256.png` URL, English
  `summary`/`description`/`usage`, four `screenshots` (raw `v0.1.0`
  `docs/screenshots/rustypad-{light,dark,black,glass}.png`); no `uninstall`, no
  `locales`. Full JSON is in the appendix below.
- `docs/addons-entry.template.json` and
  `docs/upstream-addons.patch.template` are historical/illustrative placeholders
  only, kept because `addon-check.ps1` requires the files. They are **not
  submittable** (the patch template no longer applies to current upstream
  `main`).
- The PR changed **only `addons.json`** (one entry appended after `rusty-rdc`);
  upstream `main` at merge was `471d0a4c`/PR head `f7e915ac`, merged as
  `c4f5c954` 2026-12-27T21:05:44Z, then maintainer reformat `471d0a4c`. The
  verified current state is `b7be8850` with 25 entries (`rustypad` 24th, last
  `dockplay`). For the next version, re-fetch upstream `main`, replace the
  existing `rustypad` entry (not append), regenerate the patch, run
  `git apply --check` in a fresh clone, and rerun the catalog test.

## Checklist (historical 0.1.0 submission — completed, PR #7018 merged)

- [x] Public repository created clean and `main` pushed; CI green (run
      `52125419364`).
- [x] Tag `v0.1.0` pushed (on a commit in `main`, `31ceda6`); `release.yml`
      green (both `build` and `publish` jobs, run `52125424062`); release
      created by `github-actions[bot]` with exactly `rustypad-0.1.0-x64.zip`,
      `rustypad-0.1.0-x64.zip.sha256`, `rustypad-256.png`,
      `release-metadata.json`; workflow was not full-rerun after publishing.
- [x] `scripts\prepare-addon-entry.ps1` succeeded against the public release
      (fixes `0635357` + `073a5c4`); `dist\addons-entry.json`,
      `dist\addons.patch`, `dist\addons.json.new` generated and verified
      (`git apply --check`/`git apply` at `f93bce69` and `c34d2e7c`;
      byte-identical).
- [x] `scripts\test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json`
      verified install/Open/live look/Remove + recovery through HTTPS in a
      separate RustyFiles copy (real version-to-version update remains
      untested).
- [x] Upstream `cargo test -p rf-app --lib addons_page --locked` passed with the
      final entry at `f93bce69` and `c34d2e7c` (13 passed each;
      `who_made_an_addon` 1 passed; earlier revision also 13/13 at `fc08c41`).
- [x] Every placeholder in this document replaced; "Tried"/"Not tried" updated
      truthfully.
- [x] Owner submitted PR #7018 with the title/body above (VirusTotal link
      supplied on maintainer request); merged by `gelenmedya`
      2026-12-27T21:05:44Z; entry reformatted only in `471d0a4c`; listed as
      experimental.

## Checklist for the 0.1.1 catalog update

The actionable 0.1.1 checklist is in "0.1.1 catalog update (pending)" above.
The formerly planned 0.2.0 dialog/save-safety work was moved into the 0.1.1
release candidate (not 0.2.0); 0.2.0 "Everyday comfort" features remain
planned only.

## Appendix — generated 0.1.0 catalog entry (historical reference; do not reuse)

Entry values as generated into `dist\addons.json.new` / `dist\addons-entry.json`
(both local/gitignored and not committed). JSON whitespace and `\u0027`
escaping are normalised here; string contents match the generated files
(`description`/`usage` contain single backslashes in the parsed values, i.e. a
normal `\\` escape in the raw JSON; use the generated `dist\` files as the
authoritative copies):

```json
{
    "id": "rustypad",
    "name": "rustypad",
    "version": "0.1.0",
    "license": "MIT",
    "by": "community",
    "author": "thebefast6239",
    "experimental": true,
    "source": "https://github.com/thebefast6239/rustypad",
    "files": {
        "x64": {
            "url": "https://github.com/thebefast6239/rustypad/releases/download/v0.1.0/rustypad-0.1.0-x64.zip",
            "sha256": "d1d6b8dc28574082d88cecdad8d28852695efd3dbfabc86da5bcf45d143880bd",
            "size": 6528740
        }
    },
    "icon": "https://github.com/thebefast6239/rustypad/releases/download/v0.1.0/rustypad-256.png",
    "summary": "A lightweight, native plain-text editor for Windows that follows RustyFiles' look.",
    "description": "rustypad opens, edits and saves UTF-8 plain text with safe atomic saves, external-change detection, undo and redo, and unsaved-change prompts. It is an independent community add-on for RustyFiles: by default it follows look.json live (light, dark and Black themes, colours, accent, interface font and text size, language, and Solid, Mica, Mica Alt, Acrylic or HyperGlass window materials) and falls back to Windows' system look when started on its own. HyperGlass uses RustyFiles' rf-glass engine; when a material is unavailable it falls back to Acrylic or Solid. rustypad sends nothing over the network, has no telemetry, ads, accounts or self-updater, and makes no registry or system changes; settings and local recovery snapshots stay in %APPDATA%\\rustypad and %LOCALAPPDATA%\\rustypad. Local recovery protects unsaved text if the process is ended during an update or removal. The program is unsigned.",
    "usage": "Install it, then press Open to start an empty document. rustypad also opens a file path passed on the command line. Settings are in %APPDATA%\\rustypad\\settings.json: Follow RustyFiles (default) or a local light/dark/Black theme; Word Wrap is in the View menu. Unsaved text is kept for local recovery if the process is ended before saving.",
    "screenshots": [
        "https://raw.githubusercontent.com/thebefast6239/rustypad/v0.1.0/docs/screenshots/rustypad-light.png",
        "https://raw.githubusercontent.com/thebefast6239/rustypad/v0.1.0/docs/screenshots/rustypad-dark.png",
        "https://raw.githubusercontent.com/thebefast6239/rustypad/v0.1.0/docs/screenshots/rustypad-black.png",
        "https://raw.githubusercontent.com/thebefast6239/rustypad/v0.1.0/docs/screenshots/rustypad-glass.png"
    ]
}
```
