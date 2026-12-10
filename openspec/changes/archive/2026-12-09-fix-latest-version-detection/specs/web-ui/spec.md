# Spec Delta

## ADDED Requirements

### Requirement: A file's latest version is its highest version number

Every surface that reports a file's latest version SHALL report its highest
recorded version number, never the position of a record in a feed, so a file
whose versions share a timestamp still reports the version it is actually at.

#### Scenario: Versions recorded in the same second

- **WHEN** a file has several versions recorded in the same second
- **THEN** its Changes row, its Files entry, and its timeline report its highest
  recorded version as the latest, and none of them reports a lower version of
  that second as the latest

#### Scenario: A row opens the highest version

- **WHEN** the user selects a file's row whose newest versions share a timestamp
- **THEN** the Reader opens that file's highest recorded version

#### Scenario: The timeline lists a shared second newest first

- **WHEN** a file's newest versions share a timestamp and its timeline is unfolded
- **THEN** the highest recorded version is listed first and marked current, and
  the versions of that second are listed in descending version order

#### Scenario: The update offer names the highest version

- **WHEN** a file gains a version while the Reader shows its current content
- **THEN** the version offered is the file's highest recorded version
