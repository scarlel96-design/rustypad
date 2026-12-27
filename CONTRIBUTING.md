# Contributing to rustypad

Thank you for helping make rustypad better! rustypad is a small, safety-minded
plain-text editor, and contributions of all sizes are welcome: bug reports, UI
polish, tests, documentation, and focused code changes.

## Before you start

- Read `README.md`, `docs/ARCHITECTURE.md`, and `docs/PROJECT_STATUS.md`.
- For larger features, open an issue first so the design can be agreed before
  code is written. Keep the "lightweight, native, simple" identity in mind.
- Report security issues privately as described in `SECURITY.md`, not in a
  public issue.
- By participating you agree to follow `CODE_OF_CONDUCT.md`.

## Development setup

Requirements: Windows 11 x64, Git, Rust 1.100.0 through rustup, and Visual
Studio Build Tools with the "Desktop development with C++" workload. See
`README.md` for details.

```powershell
# once
.\setup.bat

# build and run a debug copy
.\run.bat

# all automatic checks
.\check.bat
```

Or directly:

```powershell
cargo fmt --all -- --check
cargo check --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
cargo audit
```

## What we look for in a change

- **Data safety first.** Never introduce a path that silently overwrites,
  re-encodes, or partially writes a user's file. Use `file_io` for all file
  operations and add tests for failure and conflict cases.
- **Focused scope.** One logical change per pull request. Do not mix unrelated
  refactors with bug fixes.
- **No placeholders.** Buttons and menu items must work. If something is not
  implemented, do not expose it in the UI as if it were.
- **Privacy.** No telemetry, analytics, ads, account systems, or unexpected
  network calls. Never log document contents.
- **Tests.** Add unit or integration tests for new behaviour. Use temporary
  files and directories; never rely on real user documents.
- **Style.** Run `cargo fmt` and keep Clippy clean with `-D warnings`. Comments
  and identifiers are in English. Avoid `unsafe`.
- **Docs.** Update `README.md` and files under `docs/` when behaviour,
  configuration, limitations, or the manual test checklist change.
- **Add-on compatibility.** Keep the pinned `rf-glass` revision and the
  one-line `vendor/gpui_renderer_d3d11` patch documented; follow RustyFiles'
  `docs/addons.md` and keep settings outside the add-on folder.
- **Visual changes.** Include a screenshot of the running app (dark and light
  where relevant) in the pull request description.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/):

```text
feat: add recent files list
fix: keep CRLF when saving a file with mixed line endings
docs: describe external-change handling
test: cover read-only save conflicts
chore: update pinned dependencies
ci: cache cargo-audit binary
```

Keep commits small and logically complete. Do not commit `target/`, `dist/`,
logs, secrets, or local editor/tool configuration.

## Pull requests

1. Fork the repository and create a branch from `main`.
2. Make your change with tests and documentation.
3. Run `check.bat` (or the commands above) and make sure everything passes.
4. Describe what changed, why, how it was tested, and what remains manual.
   Mention the Windows version you tested on.
5. Be ready to answer review questions; code is reviewed with data safety,
   simplicity, and maintainability as the primary criteria.

## License

By contributing, you agree that your contributions are licensed under the MIT
License, the same license as the project. No contributor license agreement is
required. See `THIRD_PARTY_NOTICES.md` for third-party components.
