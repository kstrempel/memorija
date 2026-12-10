# Spec Delta

## ADDED Requirements

### Requirement: Reader opens links between memory documents

When the Reader renders a memory file's markdown, a link whose target resolves to an existing file under the memory root SHALL become an in-app link that opens that file in the Reader, in the current content and in every recorded version. Every other link SHALL keep the target written in the document.

#### Scenario: Relative link to an existing memory file

- **WHEN** a memory file contains a link such as `[alpha](projects/alpha.md)` and that file exists in the memory root
- **THEN** the Reader renders the link so that following it opens that file in the Reader, without leaving the viewer

#### Scenario: Link in a recorded version

- **WHEN** the user selects a recorded version whose content links to another existing memory file
- **THEN** that version's link opens the linked file in the Reader, and the screen still marks the shown version as historical

#### Scenario: Link to a file that does not exist

- **WHEN** a memory file links to a path under the memory root where no file exists
- **THEN** the link keeps the target written in the document rather than becoming an in-app link

#### Scenario: External link is untouched

- **WHEN** a memory file links to `https://example.com` or a `mailto:` address
- **THEN** the link keeps that target and is not turned into an in-app link

#### Scenario: In-page fragment is untouched

- **WHEN** a memory file links to `#section` within itself
- **THEN** the link keeps that target and is not turned into an in-app link

#### Scenario: Link to a directory is untouched

- **WHEN** a memory file links to a path that is a directory under the memory root
- **THEN** the link keeps the target written in the document rather than becoming an in-app link

#### Scenario: Link with a fragment opens the file

- **WHEN** a memory file links to `projects/alpha.md#notes` and that file exists
- **THEN** the link opens `projects/alpha.md` in the Reader, and the viewer does not scroll to the fragment

#### Scenario: Link text is preserved

- **WHEN** a link to an existing memory file becomes an in-app link
- **THEN** the text the author wrote for it is shown unchanged

### Requirement: Memory-file links resolve against the shown file

A relative link target SHALL resolve against the directory of the file being rendered, a target beginning with `/` SHALL resolve against the memory root, and a leading `/memories` SHALL be accepted as the rest of the tool accepts it. A target that resolves to the memory root itself SHALL NOT become an in-app file link.

#### Scenario: Sibling link

- **WHEN** `projects/alpha.md` links to `beta.md` and `projects/beta.md` exists
- **THEN** the link opens `projects/beta.md` in the Reader

#### Scenario: Parent-directory link that stays inside the root

- **WHEN** `projects/alpha.md` links to `../MEMORY.md` and that file exists under the memory root
- **THEN** the link opens `MEMORY.md` in the Reader

#### Scenario: Root-relative link

- **WHEN** a file in a nested directory links to `/notes/ideas.md` and `notes/ideas.md` exists
- **THEN** the link opens `notes/ideas.md` in the Reader

#### Scenario: Prefixed link

- **WHEN** a memory file links to `/memories/notes/ideas.md` and `notes/ideas.md` exists
- **THEN** the link opens `notes/ideas.md` in the Reader, as the same path without the prefix would

#### Scenario: Link to the memory root itself

- **WHEN** a memory file links to `/` or `/memories`
- **THEN** the link keeps the target written in the document rather than becoming an in-app file link

### Requirement: A link that escapes the memory root is refused

A link whose target leaves the memory root by `..` traversal or by a symlink pointing outside SHALL be rendered as plain, non-clickable text instead of an in-app link, reusing the same path-safety rules as the rest of the tool.

#### Scenario: Traversal link is not clickable

- **WHEN** a memory file links to `../../secrets.txt`
- **THEN** the Reader renders that link's text as plain, non-clickable text and it cannot be followed

#### Scenario: Link through a symlink that leaves the root

- **WHEN** a memory file links to a path whose symlink resolves outside the memory root
- **THEN** the Reader renders that link's text as plain, non-clickable text and no content outside the root is reached

#### Scenario: The refused text stays readable

- **WHEN** a link is refused and rendered as text
- **THEN** its text is still shown in the file's content, styled as ordinary text

### Requirement: Document links keep the viewer read-only and script-strict

Rewriting document links SHALL NOT create, change, or delete any memory file or version record, SHALL NOT widen the Content-Security-Policy, SHALL NOT expose content the Reader could not already render, and SHALL leave the raw markdown offered for copying exactly as written.

#### Scenario: No memory is changed

- **WHEN** the Reader renders a file whose links are rewritten
- **THEN** no memory file or version record is created, changed, or deleted

#### Scenario: The policy stays as it was

- **WHEN** a page that shows a rewritten document link is requested
- **THEN** its Content-Security-Policy is unchanged from the rest of the viewer

#### Scenario: Copied markdown keeps the original targets

- **WHEN** the user copies the shown file's markdown and it contains links that were rewritten for display
- **THEN** the copied text holds the targets exactly as the source has them

#### Scenario: A refused link exposes nothing

- **WHEN** a link that escapes the memory root is rendered as text
- **THEN** no content outside the memory root is fetched or shown
