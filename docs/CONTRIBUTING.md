# Contributing to CAPTURA

Thanks for your interest in CAPTURA.

## Before contributing

- Check existing issues before opening a duplicate.
- For substantial changes, open an issue to discuss the design first.
- Keep pull requests focused and explain how the change was tested.

## Development

```powershell
cargo fmt --all -- --check
cargo check --all-targets
cargo test --all-targets
```

## Pull request checklist

- [ ] Code is formatted.
- [ ] Relevant tests are included.
- [ ] Windows compatibility impact is explained.
- [ ] No secrets, recordings, or personal data are committed.
- [ ] Documentation is updated.
- [ ] Performance claims include reproducible measurements.

## Project principles

Prefer small modules, clear errors, bounded resource usage, and privacy-preserving defaults. Do not add analytics or automatic uploads without an explicit, documented opt-in design.
