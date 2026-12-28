# Spec Delta

## ADDED Requirements

### Requirement: CI builds Linux and Windows release targets on every change

The automated checks SHALL compile an optimized binary for `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc` on every change, so a change that breaks either CI-built platform is caught before release. `aarch64-apple-darwin` is tested on macOS by the test matrix and built by the release workflow rather than by the per-change CI build matrix.

#### Scenario: CI-built targets compile

- **WHEN** the automated checks run for a change
- **THEN** an optimized binary is built for `x86_64-unknown-linux-gnu` and `x86_64-pc-windows-msvc`, each build is reported separately, and no `aarch64-apple-darwin` release build runs

#### Scenario: A platform-only break is caught

- **WHEN** a change compiles on one CI-built platform but not the other
- **THEN** the check for the failing target fails while the passing target still reports success

## REMOVED Requirements

### Requirement: Every supported target is built on every change

**Reason**: The `aarch64-apple-darwin` release build duplicated compilation already covered by `test (macos-latest)` and repeatedly queued on scarce macOS runners. CI now builds release binaries only for Linux and Windows; macOS remains tested in CI and built by the release workflow.

**Migration**: The replacement requirement "CI builds Linux and Windows release targets on every change" defines the per-change build matrix; `aarch64-apple-darwin` remains a supported target under the "Supported targets" requirement and is built by the release workflow.
