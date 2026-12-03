# Paperphase repository instructions

- Use short, descriptive commit subjects. Put detailed change descriptions and
  relevant verification in `changelog.md`.
- Version 1.0.0 marks the first stable stage. Increment the host minor version
  on every subsequent commit, except documentation-only commits. Record those
  under `## Unreleased` in the changelog. A documentation change that regenerates
  an embedded file in `web/dist` changes the host and is not documentation-only.
  Keep Cargo.toml,
  workspace package versions in Cargo.lock and changelog version information consistent.
  Official plugins have independent versions.
- Keep agreed plans in `docs/planning`. Document implemented features in
  `docs/design`, with concise explanations of data structures, algorithms, and
  diagrams or actual screenshots where useful. Put operator instructions in
  `docs/usage`.
- For Rust changes, the complete validation command is `sh scripts/check.sh`.
  It requires the `wasm32-unknown-unknown` target and loopback socket access.
  See `docs/usage/foundation-harness.md` for details. Keep desktop validation
  distinct from pending Pi, Google account, and physical display validation.
