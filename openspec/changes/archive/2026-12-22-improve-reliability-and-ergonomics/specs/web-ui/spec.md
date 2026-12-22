# Spec Delta

## MODIFIED Requirements

### Requirement: Changes appear without manual reload

While any screen is open, the viewer SHALL detect newly recorded changes in the version store and newly appearing, modified, or disappearing files anywhere under the memory root (including subdirectories), and update the visible screen automatically without the user reloading or losing live updates when switching screens.

#### Scenario: Agent records a change while the page is open

- **WHEN** an agent session records a new version of a memory file while the Changes screen is open
- **THEN** the feed gains that change within a few seconds without user action

#### Scenario: External change in a subdirectory is detected

- **WHEN** a file in a subdirectory of the memory root is created, modified, or deleted outside the `memory` tool while the viewer is open
- **THEN** the viewer detects the change and updates the open screen within a few seconds without a reload

#### Scenario: Agent records a change while the Reader is open

- **WHEN** the file shown in the Reader gains a new version while it is open
- **THEN** the Reader shows that the file changed and offers the new version without a reload

#### Scenario: Switching screens keeps updates flowing

- **WHEN** the user moves from one screen to another without reloading the browser
- **THEN** live updates continue on the new screen without reconnecting or refreshing

### Requirement: Reader opens links between memory documents

When the Reader renders a memory file's markdown, a link whose target resolves to an existing file under the memory root SHALL become an in-app link that opens that file in the Reader (preserving the originating list context `changes`, `files`, or `search`), in the current content and in every recorded version. Every other link SHALL keep the target written in the document.

#### Scenario: Relative link to an existing memory file

- **WHEN** a memory file contains a link such as `[alpha](projects/alpha.md)` and that file exists in the memory root
- **THEN** the Reader renders the link so that following it opens that file in the Reader, without leaving the viewer

#### Scenario: Link opened from Search preserves search context

- **WHEN** the user opens a file from the Search screen and follows an internal link to another memory file
- **THEN** the opened file's back link still returns to the Search screen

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
