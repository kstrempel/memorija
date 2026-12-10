# Spec Delta

## MODIFIED Requirements

### Requirement: Supported targets

The project SHALL ship binaries for `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc`.

#### Scenario: Target list is complete

- **WHEN** the release artifacts for a version are listed
- **THEN** there is exactly one archive for each supported target, and no other platform is claimed as supported

#### Scenario: Intel macOS is not a supported target

- **WHEN** the supported targets are listed
- **THEN** `x86_64-apple-darwin` is not among them, and no Intel macOS archive is built or published
