# Spec Delta

## ADDED Requirements

### Requirement: Reader offers copying the shown markdown

The Reader SHALL offer a labelled control, reachable by keyboard with an accessible name, that copies the raw markdown of the content it is showing to the system clipboard as text. For HEAD that is the file's current content; for a past version it is that recorded version's content. The copied text SHALL be the exact source, not text reconstructed from the rendered HTML.

#### Scenario: Copy the current content

- **WHEN** the Reader shows a file's current content and the user activates the copy control
- **THEN** the file's raw markdown is placed on the clipboard

#### Scenario: Copy a past version

- **WHEN** the Reader shows a recorded version and the user activates the copy control
- **THEN** that version's recorded markdown is placed on the clipboard, not the file's current content

#### Scenario: The exact source is copied

- **WHEN** the shown content contains headings, fenced code blocks, tables, indentation, or HTML written as text
- **THEN** the clipboard holds those characters as the source file has them, with no rendering applied

#### Scenario: Copy follows the shown version

- **WHEN** the user switches between HEAD and a recorded version and activates the copy control after each switch
- **THEN** each copy holds the markdown of the version on screen at that moment

#### Scenario: No content to copy

- **WHEN** the Reader shows a missing file, an unreadable file, or no file selected
- **THEN** the copy control is not offered for that content

### Requirement: Copy control reports success and failure

The Reader SHALL confirm a successful copy visibly, and SHALL show a clear message when the clipboard is unavailable or the browser refuses the write. A failed copy SHALL NOT be presented as an error page or leave the Reader, and SHALL leave the shown file, version, and scroll position unchanged.

#### Scenario: Successful copy is confirmed

- **WHEN** a copy succeeds
- **THEN** the Reader shows a brief confirmation that the markdown was copied, and the screen otherwise stays as it was

#### Scenario: Clipboard is unavailable or refused

- **WHEN** the browser has no clipboard API, refuses the write, or the page is not served from a context that allows it
- **THEN** the Reader shows a clear message that the markdown could not be copied, without an error page and with the content still readable

#### Scenario: A failed copy leaves the page intact

- **WHEN** a copy attempt fails
- **THEN** the same file and version remain shown, the rest of the page keeps working, and live updates continue

### Requirement: Copying the markdown keeps the viewer read-only

The copy control SHALL NOT create, change, or delete any memory file or version record, and SHALL NOT widen the viewer's Content-Security-Policy or add a script source.

#### Scenario: No memory is changed

- **WHEN** the user copies a file's markdown
- **THEN** no memory file or version record is created, changed, or deleted

#### Scenario: The policy stays as it was

- **WHEN** the page that offers the copy control is requested
- **THEN** its Content-Security-Policy is unchanged from the rest of the viewer

### Requirement: Copied markdown comes from the shown file only

The raw markdown the viewer makes available for copying SHALL be resolved through the same memory-root sandbox as the rendered content, SHALL be the content of the file and version the Reader is showing, and SHALL NOT expose any path or content the Reader could not already render.

#### Scenario: The sandbox still applies

- **WHEN** a copy is requested for a path that escapes the memory root by traversal or by a symlink
- **THEN** the request is refused as it is for the rendered content and no content outside the root is exposed

#### Scenario: Only the shown content is available

- **WHEN** the Reader shows one file or version
- **THEN** the copy holds that content alone, not another file's content or another version's
