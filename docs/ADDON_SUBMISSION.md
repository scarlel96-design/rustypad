# Submitting rustypad to the RustyFiles add-on list (historical record)

> **Historical — merged and listed.** PR
> [#7018](https://github.com/gelenmedya/rustyfiles/pull/7018) was merged by
> maintainer `gelenmedya` on 2026-12-27T21:05:44Z (merge commit
> `c4f5c9542496a844658bcefc757f35142ab2d3de`; head `f7e915ac`; only
> `addons.json`, +27/-0). `rustypad` 0.1.0 is listed in upstream `addons.json`
> as a community add-on marked **experimental** (24th of 25 entries at verified
> `main` `b7be8850`, last `dockplay`). Maintainer commit `471d0a4c` reformatted
> only whitespace (6→2 spaces) and wrote `'` instead of `\u0027`; parsed JSON of
> the entry equals the generated entry. This page and the PR body below are the
> historical 0.1.0 record; they are not a pending submission. Next-version
> requirements are summarized under "Next version (0.2.0) — maintainer
> requirements" below.

This is the **historical** submission material for a pull request to
[`gelenmedya/rustyfiles`](https://github.com/gelenmedya/rustyfiles). All links
and values below were verified against the public release and upstream `main`:
fresh upstream audit at `fc08c41` (2026-12-27), catalog patch/tests at
`f93bce69` and `c34d2e7c`, PR merged 2026-12-27T21:05:44Z, post-merge check at
`b7be8850`.

## Next version (0.2.0) — maintainer requirements (in progress; release and catalog update not done yet)

- Change the existing `rustypad` entry in `addons.json` in place: new `version`,
  release URL, SHA-256 and size (do **not** append a duplicate entry).
  `scripts/prepare-addon-entry.ps1` currently appends and needs a
  replace-existing-entry mode before the next catalog update.
- Put a **new VirusTotal scan link** for the new ZIP in the PR. The maintainer
  confirmed the 0.1.0 scan showed no detections and the entry SHA-256 matched
  the release; `docs/addons.md` (unchanged since `52ab3c6c`) requires source
  review + CI ZIP SHA-256 + VirusTotal scan before a new entry/update.
- Use a PR title in the `docs/addons.md` style example (line ~166):
  "rustypad in the add-on list is 0.2.0".
- Build the new ZIP only through the tag-triggered GitHub Actions
  `release.yml` (never upload by hand); rerun upstream
  `cargo test -p rf-app --lib addons_page --locked` in a separate clone with
  the updated entry; change only `addons.json` in the PR.
- Maintainer feedback also requests save safety in the next release: resolve
  symbolic links and preserve hand-set permissions (`ReplaceFileW` for existing
  files), with regression tests; plus the RustyFiles-style Open/Save picker is
  a known 0.1.0 gap. **Status 2026-12-28:** both are implemented in the
  uncommitted 0.2.0 working tree (base HEAD `d674dd6`): COM
  `IFileOpenDialog`/`IFileSaveDialog` dialogs (RustyFiles picker when its
  per-user hook is enabled; 8 live scenarios passed) and symlink/junction-aware
  saving with `ReplaceFileW` (creation time/DACL/ADS/hidden verified locally;
  hard links broken; retarget conflict; error mapping; temp path shown without
  the `\\?\` prefix). Local verification: full `check.bat` passed on 2026-12-28
  with 128 tests (77 unit + 29 `file_io` + 16 `recovery` + 6 `startup`,
  including a cross-folder symlink test); **8 file-symlink tests skipped** on
  this non-admin machine (Windows error 1314) and still to run on a
  symlink-capable machine/CI; independent reviewer APPROVE (no
  BLOCKER/HIGH/MEDIUM). Not yet released; the version is still `0.1.0`;
  release, catalog PR and VirusTotal link are still pending. Details in
  `docs/PROJECT_STATUS.md` "0.2.0 work in progress".

## PR title (historical, merged as PR #7018)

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

## Catalog entry and minimal patch (historical 0.1.0 artifacts)

Final deliverables were generated by the script into gitignored `dist\` and were
**not committed**; the authoritative copies live on the owner's machine. The
patch below was merged by PR #7018 (merge commit `c4f5c954`); the maintainer
then reformatted only whitespace/apostrophes in `471d0a4c`. Current upstream
`main` `b7be8850` has `rustypad` at index 23 of 25 entries (last `dockplay`).
For the next version the existing entry must be replaced, not appended:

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

## Checklist for the next catalog update (0.2.0, in progress; not released)

- [x] Implement the dialog/save fixes in the working tree (COM
      `IFileOpenDialog`/`IFileSaveDialog` dialogs and symlink-aware/
      `ReplaceFileW` saves; 2026-12-28, uncommitted on base HEAD `d674dd6`).
- [ ] Run the 8 file-symlink tests on a symlink-capable machine/CI (Developer
      Mode or elevated; skipped locally with Windows error 1314); manual checks;
      commit the working tree (automated `check.bat` passed 2026-12-28 with 128
      tests; reviewer APPROVE, no BLOCKER/HIGH/MEDIUM).
- [ ] Bump version, commit on `main`, tag `vX.Y.Z`; let tag-triggered
      `release.yml` build/publish the new ZIP and assets.
- [ ] Update `scripts\prepare-addon-entry.ps1` to replace the existing entry
      (it currently appends); rerun against current upstream `main`.
- [ ] Build new ZIP with the dialog/save fixes; run automated tests, review and
      manual checks.
- [ ] Include a new VirusTotal scan link for the new ZIP in the PR; PR title in
      `docs/addons.md` style (e.g. "rustypad in the add-on list is 0.2.0");
      change only `addons.json`; rerun upstream catalog tests.
- [ ] Verify a real version-to-version update from 0.1.0 to the new public
      release in an isolated stand.

## Appendix — generated catalog entry (reference)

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
