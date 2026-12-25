# Pull request

## Summary

<!-- What does this change, and why? Link the issue it addresses if there is one. -->

## Related issue

<!-- e.g. "Closes #123", "Refs #456". Write "None" if there is no issue. -->

## Type of change

- [ ] Bug fix
- [ ] New feature (primitive, CSG operation, DSL feature, CLI/MCP tool, import/export)
- [ ] Documentation or extras
- [ ] Performance or robustness improvement
- [ ] Refactor with no behaviour change
- [ ] Chore (CI, tooling, repository housekeeping)

## How was this tested?

<!-- Tell reviewers what you ran and what you saw. Paste key output, metrics, or before/after numbers. -->

- [ ] `cargo test` passes locally
- [ ] `cargo build --release` succeeds and the stripped release binary stays within the sub-2 MB target
- [ ] New or changed behaviour is covered by tests (watertightness, volume/area checks, round-trip I/O, or DSL/CLI/MCP level tests as appropriate)
- [ ] I manually checked at least one end-to-end flow (scene or API call to STL/OBJ output) when the change touches user-facing behaviour

## Checklist

- [ ] No new third-party dependencies: millmesh is standard-library only, and `Cargo.toml` stays dependency-free unless this was agreed in an issue first
- [ ] The code builds on the declared MSRV (Rust 1.74) and avoids newer standard-library APIs
- [ ] Public API, DSL, CLI, or MCP changes are reflected in the docs and examples
- [ ] User-visible changes are recorded under `## [Unreleased]` in `CHANGELOG.md`
- [ ] Numeric guidance or tolerance changes in `extras/` name their source and keep the "your machine will differ, print a test coupon" warning
- [ ] New scenes, examples, or docs avoid claiming capabilities millmesh does not have
- [ ] No build artifacts, large exported STL/OBJ files, credentials, or personal data are included
- [ ] Commits are focused and their messages explain the "why"

## Notes for reviewers

<!-- Anything you are unsure about, follow-up work you deliberately left out, or areas where you want a second opinion. -->
