# Proposal

## Why

The `build (aarch64-apple-darwin)` CI job compiles the same macOS code that `test (macos-latest)` already builds and exercises, and it frequently waits in the queue for scarce macOS runners. That slows PR feedback without catching much that the macOS test run does not.

## What Changes

- Remove the `aarch64-apple-darwin` entry (and its `macos-latest` matrix row) from the `build` job in `.github/workflows/ci.yml`, leaving Linux (`x86_64-unknown-linux-gnu`) and Windows (`x86_64-pc-windows-msvc`) release builds in CI.
- Keep `test (macos-latest)` in CI and keep the `aarch64-apple-darwin` build and packaging in `.github/workflows/release.yml`, so macOS remains tested on every change and shipped in releases.
- Update the `ci-release` spec so CI's per-change release build requirement covers the Linux and Windows targets, while `aarch64-apple-darwin` remains one of the supported release targets.
- Update the "CI and releases" section of `README.md` to match.

## Capabilities

### New Capabilities

### Modified Capabilities

- `ci-release`: Per-change CI release builds cover Linux and Windows only; `aarch64-apple-darwin` remains a supported target tested on macOS in CI and built by the release workflow.

## Impact

- `.github/workflows/ci.yml`: Drop the `aarch64-apple-darwin` build matrix entry.
- `README.md`: Update the CI and releases description.
- `openspec/specs/ci-release/spec.md`: Updated via delta spec on archive.
- No runtime code, APIs, dependencies, or release artifacts change.
