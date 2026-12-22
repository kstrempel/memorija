# Spec Delta

## MODIFIED Requirements

### Requirement: Memory-file links resolve against the shown file

A relative link target SHALL resolve against the directory of the file being rendered, falling back to resolving against the memory root when no file exists at the directory-relative path; a target beginning with `/` SHALL resolve against the memory root, and a leading `/memories` SHALL be accepted as the rest of the tool accepts it. A target that resolves to the memory root itself SHALL NOT become an in-app file link.

#### Scenario: Sibling link

- **WHEN** `projects/alpha.md` links to `beta.md` and `projects/beta.md` exists
- **THEN** the link opens `projects/beta.md` in the Reader

#### Scenario: Parent-directory link that stays inside the root

- **WHEN** `projects/alpha.md` links to `../MEMORY.md` and that file exists under the memory root
- **THEN** the link opens `MEMORY.md` in the Reader

#### Scenario: Root-relative link

- **WHEN** a file in a nested directory links to `/notes/ideas.md` and `notes/ideas.md` exists
- **THEN** the link opens `notes/ideas.md` in the Reader

#### Scenario: Unprefixed store-relative link from a nested file

- **WHEN** `dreaming/last-run.md` links to `dreaming/findings/2026-12-17-proposal.md` (without a leading `/`), no file exists at `dreaming/dreaming/findings/2026-12-17-proposal.md`, and `dreaming/findings/2026-12-17-proposal.md` exists
- **THEN** the link opens `dreaming/findings/2026-12-17-proposal.md` in the Reader

#### Scenario: Directory-relative link takes precedence over store-root fallback

- **WHEN** `projects/alpha.md` links to `notes/ideas.md` and both `projects/notes/ideas.md` and `notes/ideas.md` exist
- **THEN** the link opens `projects/notes/ideas.md` in the Reader

#### Scenario: Prefixed link

- **WHEN** a memory file links to `/memories/notes/ideas.md` and `notes/ideas.md` exists
- **THEN** the link opens `notes/ideas.md` in the Reader, as the same path without the prefix would

#### Scenario: Link to the memory root itself

- **WHEN** a memory file links to `/` or `/memories`
- **THEN** the link keeps the target written in the document rather than becoming an in-app file link

## ADDED Requirements

### Requirement: Direct memory-file URLs open in the Reader

When a browser requests a non-API path that is not a built-in viewer route or asset and that path resolves safely to an existing file under the memory root, the viewer SHALL redirect to the Reader address for that file. Requests for paths that do not match an existing file under the memory root, or that attempt to escape the memory root, SHALL continue to serve the viewer shell (which displays the not-found screen) without exposing anything outside the root.

#### Scenario: Direct request to an existing memory file path

- **WHEN** a client requests `GET /dreaming/findings/2026-12-17-proposal.md` and `dreaming/findings/2026-12-17-proposal.md` exists under the memory root
- **THEN** the server responds with a redirect to `/file?path=dreaming/findings/2026-12-17-proposal.md`

#### Scenario: Direct request to a missing memory file path

- **WHEN** a client requests `GET /dreaming/findings/missing.md` and no such file exists under the memory root
- **THEN** the server serves the viewer shell, which renders the not-found screen

#### Scenario: Direct request attempting traversal outside the memory root

- **WHEN** a client requests a path that escapes the memory root via traversal or symlink
- **THEN** the server does not redirect or expose any external file and serves the viewer shell
