# Tasks

## 1. Drop the CI Apple Darwin build

- [x] 1.1 Remove the `macos-latest` / `aarch64-apple-darwin` entry from the `build` job matrix in `.github/workflows/ci.yml`; verify the YAML parses and the `build` matrix contains only the Linux and Windows rows
- [x] 1.2 Confirm the `test` job still includes `macos-latest` and `.github/workflows/release.yml` still builds and packages `aarch64-apple-darwin`; verify no macOS test or release coverage changed
- [x] 1.3 Update the "CI and releases" section of `README.md` to state that CI builds release binaries for Linux and Windows while macOS is tested in CI and built by the release workflow; verify `aarch64-apple-darwin` is no longer described as a per-change CI build

## 2. Verification

- [x] 2.1 Run `openspec validate drop-ci-apple-darwin-build` and verify it passes
- [x] 2.2 Review `git diff` and verify only `.github/workflows/ci.yml` and `README.md` changed outside OpenSpec artifacts

## Workflow follow-up

- Archive the change after review.
- On archive, bump the `Cargo.toml` version from `0.25.1` to `0.25.2` (patch bump for a small CI/docs change).
