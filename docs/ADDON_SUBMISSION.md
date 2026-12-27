# Submitting rustypad to the RustyFiles add-on list

This is the prepared submission material for a future pull request to
[`gelenmedya/rustyfiles`](https://github.com/gelenmedya/rustyfiles). Nothing
here has been sent yet. Replace every `<...>` placeholder with real values from
the public repository and GitHub Actions release before opening the PR; never
reuse a local build hash or invent a URL/username.

## PR title

```text
rustypad joins the add-on list
```

## PR body (English)

```markdown
## What it is

rustypad is an independent, MIT-licensed, native plain-text editor for Windows
x64 and a community add-on for RustyFiles. It opens, edits and saves UTF-8 text
(with or without BOM, CRLF/LF preserved), refuses binary/UTF-16/UTF-32/invalid
UTF-8/oversized files untouched, saves atomically with external-change checks,
and keeps the interface small and quiet.

- Source: https://github.com/<OWNER>/rustypad
- License: MIT
- Version: 0.1.0
- CI run that built the package: <ACTIONS_RUN_URL>
- Release assets:
  - https://github.com/<OWNER>/rustypad/releases/download/v0.1.0/rustypad-0.1.0-x64.zip
  - https://github.com/<OWNER>/rustypad/releases/download/v0.1.0/rustypad-0.1.0-x64.zip.sha256
  - https://github.com/<OWNER>/rustypad/releases/download/v0.1.0/rustypad-256.png
  - https://github.com/<OWNER>/rustypad/releases/download/v0.1.0/release-metadata.json
- Icon: https://github.com/<OWNER>/rustypad/releases/download/v0.1.0/rustypad-256.png
- Screenshots:
  - https://raw.githubusercontent.com/<OWNER>/rustypad/v0.1.0/docs/screenshots/rustypad-light.png
  - https://raw.githubusercontent.com/<OWNER>/rustypad/v0.1.0/docs/screenshots/rustypad-dark.png
  - https://raw.githubusercontent.com/<OWNER>/rustypad/v0.1.0/docs/screenshots/rustypad-black.png
  - https://raw.githubusercontent.com/<OWNER>/rustypad/v0.1.0/docs/screenshots/rustypad-glass.png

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
`.github/workflows/release.yml` from tag `v0.1.0` (two jobs: read-only `build`
and write-only `publish`) and attached to the release by
`github-actions[bot]`. `rustypad.exe`, `README.md`, `LICENSE` and
`THIRD_PARTY_NOTICES.md` are at the ZIP root. SHA-256 and size are pinned in
the list entry from the CI release (`release-metadata.json`); no ARM64 package
is claimed.

## Tried

Tested on Windows 11 Pro x64 (NT 10.0.26300) with real GPU (NVIDIA RTX 3060):
- public GitHub Actions workflows: first run on 2026-12-27 (pre-clean history)
  passed CI and the release `build` job; the `publish` job exposed a draft-URL
  check bug (fixed locally). No published release yet — **update this line after
  the clean-history release** with the real run URL;
- installed public release with SHA-256 check and Open/Remove: **to be done
  after release**;
- isolated test copy of RustyFiles 1.3.5-nightly (separate config via
  `RUSTYFILES_CONFIG_DIR`, `RUSTYFILES_MULTI_INSTANCE=1`, local test manifest)
  before public release:
  - install from the Add-ons card and Open; launch command line was
    `rustypad.exe --theme system --lang system` with `RUSTYFILES_LOOK`;
  - live follow while typing unsaved text (text preserved): Light/Dark/Black,
    accent colour, text size 100→125%, Mica→Solid→HyperGlass, Mica, Acrylic;
  - live look.json replacement tests for Russian language, custom font,
    palette/accent overrides, HyperGlass parameters;
  - Remove while rustypad had unsaved text: process ended, add-on folder
    deleted, settings/recovery preserved, recovery offered and restored on
    standalone relaunch;
  - local manifest update 0.1.0→0.1.1 simulation (same archive under 0.1.1):
    old version folder replaced, `installed.json` switched, user data preserved;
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
- Automated tests: `cargo fmt --check`, `cargo check --all-targets --locked`,
  `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`
  (115 passed: 75 unit + 18 `file_io` + 16 `recovery` + 6 `startup`),
  `cargo build --release --locked`, `cargo audit` all pass locally.
- Local real-process recovery check (`test-recovery-e2e.bat`, Win32 window
  messages, isolated temp config): 8/8 passed twice on 2026-12-27
  (`E2E_RECOVERY_OK`) — continuous typing snapshot, forced kill keeps it,
  Restore handoff removes source after writing the new snapshot, kill right
  after Restore keeps the new snapshot, second restore works.
- Upstream catalog test `cargo test -p rf-app --lib addons_page --locked` run in
  a separate clone of RustyFiles at the audited commit with
  `docs/upstream-addons.patch.template` applied to `addons.json`: **11 passed,
  0 failed** (upstream file restored afterwards; rerun with the final entry
  after release before opening the PR).

## Not tried yet

- public GitHub Actions tag release with published assets (two-job `build` +
  `publish` workflow, `github-actions[bot]` provenance) and real download over
  HTTPS from it — the first GitHub run passed CI and the release `build` job;
  the `publish` draft-URL check was fixed locally and awaits the clean-history
  rerun by the owner (no published release yet);
- real RustyFiles installed from the **public** release (the local stand used a
  local manifest before the public release existed);
- a second real public release for an update (update was simulated locally,
  including the owner-guided `test-addon-lifecycle.bat` script — local
  same-bytes 0.1.0→0.1.1 simulation, not public HTTPS);
- full interactive run of `test-addon-lifecycle.bat` (script logic validated
  locally; flow needs owner clicks);
- manual visual review of the new recovery failure warnings (status bar,
  unsaved prompt, inline dialog error) in English and Russian;
- DPI scaling 125%/150% manual display check (layout was tested at 87–125%
  text_percent at 100% DPI);
- physical Cyrillic keyboard/IME and clipboard manual check (automated
  character messages covered ASCII; code path is unchanged from MVP);
- ARM64 build.
```

## Catalog entry and minimal patch

- Final entry: generated only from the public CI release by
  `scripts/prepare-addon-entry.ps1` into `dist\addons-entry.json`.
- Minimal patch: generated into `dist\addons.patch`, which appends the entry at
  the end of `addons.json` and changes nothing else.
- Before the public release exists, `docs/addons-entry.template.json` and
  `docs/upstream-addons.patch.template` are clearly marked placeholders; the
  patch template applies cleanly to upstream `addons.json` at commit
  `d8a815dac73a374ae00fd76a747cae0e1d870ca8` but contains `<GITHUB_USERNAME>`,
  `<SHA256_X64_FROM_CI_RELEASE>` and size `0` and must not be submitted.

Expected entry fields (matching upstream `AddonInfo`): `id: rustypad`, `name:
rustypad`, `version`, `license: MIT`, `by: community`, `author: <real GitHub
owner>`, `experimental: true`, `source`, `files.x64 {url, sha256, size}`, `icon`,
`summary`, `description`, `usage`, `screenshots`; no `uninstall`.

## Checklist before sending the PR

- [ ] Public repository created and `main` pushed; CI green.
- [ ] Tag `v0.1.0` pushed (on a commit in `main`); `release.yml` green (both
      `build` and `publish` jobs); release created by `github-actions[bot]`
      with ZIP, `.sha256`, `rustypad-256.png`, `release-metadata.json`; do not
      full-rerun the workflow after publishing or delete the release/tag.
- [ ] `scripts/prepare-addon-entry.ps1` succeeded; `dist\addons-entry.json` and
      `dist\addons.patch` generated from that release.
- [ ] `scripts\test-addon.ps1 -SkipPackage -PublicEntry dist\addons-entry.json`
      verified install/Open/live look/Remove/update through HTTPS in a separate
      RustyFiles copy.
- [ ] Upstream `cargo test -p rf-app --lib addons_page` rerun and passed in a
      separate clone with the final entry; final result written above.
- [ ] Every `<...>` placeholder in this document replaced and "Tried"/"Not
      tried" updated truthfully.
- [ ] PR opens against `gelenmedya/rustyfiles` changing only `addons.json`
      (one entry appended).
