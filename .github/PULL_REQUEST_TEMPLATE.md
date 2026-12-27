## Summary

<!-- What does this change and why? -->

## Type of change

- [ ] Bug fix
- [ ] New feature
- [ ] Documentation
- [ ] Refactor / tests / CI

## How it was tested

- [ ] `check.bat` (format, check, clippy, tests, debug + release build, `cargo audit`)
- [ ] Release build (`build.bat` or `cargo build --release --locked`)
- [ ] `package.bat` and `addon-check.bat` when packaging/integration changes
- [ ] Manual UI check on Windows 11 x64
- [ ] Not tested yet (explain below)

### Manual checks performed

<!-- Steps you ran in the app, or "not applicable". Use synthetic test files only. -->

## Data-safety checklist

- [ ] File reads still refuse binary, unknown-encoding, and oversized content untouched.
- [ ] Saves still use the atomic + fingerprint-checked path.
- [ ] No document contents are logged, stored in settings, or sent anywhere.
- [ ] No telemetry, analytics, ads, accounts, or new network calls were added.

## Screenshots

<!-- Required for visible UI changes: attach dark and light screenshots when relevant. -->

## Documentation

- [ ] Documentation updated (`README.md`, `docs/*`, `CHANGELOG.md`, manual checklist) if needed.
- [ ] No unrelated changes are included.
