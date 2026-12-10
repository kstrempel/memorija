# Spec Delta

## MODIFIED Requirements

### Requirement: Viewer presents each screen at its own address

The viewer SHALL serve five screens at distinct addresses: Dream, Changes, Files, Search, and the Reader (a single memory file). It SHALL show a shared navigation offering the Dream, Changes, Files, and Search screens and marking the one in view. `/` SHALL show the Dream screen when the store has a last dream run, and the Changes screen otherwise. The Reader SHALL have no navigation entry: it is opened from a change, a file, or a search result, and its own back link returns to the screen it was opened from.

#### Scenario: Each screen has its own address

- **WHEN** the user opens the Dream, Changes, Files, Search, or Reader address
- **THEN** that screen is shown, and the shared navigation marks the Dream, Changes, Files, and Search screens as current when they are open

#### Scenario: The navigation offers no Reader entry

- **WHEN** any screen is shown
- **THEN** the shared navigation offers the Dream, Changes, Files, and Search screens and no Reader entry

#### Scenario: The Reader is opened from a change or a file

- **WHEN** the user selects a change or a file entry
- **THEN** the Reader is shown at that file, with the shared navigation marking no entry as current

#### Scenario: The Reader is opened from a search result

- **WHEN** the user selects a search result
- **THEN** the Reader is shown at that file, and its back link returns to the search screen with the query intact

#### Scenario: Root address lands on the last run

- **WHEN** the store holds a last dream run and the user opens `/` without any other address detail
- **THEN** the Dream screen is shown

#### Scenario: Root address lands on Changes

- **WHEN** the store holds no last dream run and the user opens `/`
- **THEN** the Changes screen is shown instead of an error or an empty Dream screen

#### Scenario: Reload and history restore the screen

- **WHEN** the user reloads the browser, or moves back and forward in its history
- **THEN** the previously shown screen is shown again with the same filters, query, and file selection

#### Scenario: Unknown screen address

- **WHEN** the user opens an address the viewer does not serve
- **THEN** a clear not-found screen is shown with a way back to Changes, not a bare error

#### Scenario: Reader returns to its origin

- **WHEN** the user follows the Reader's back link
- **THEN** the screen the file was opened from is shown again

## ADDED Requirements

### Requirement: Dream screen shows the last run report

The viewer SHALL serve a Dream screen at `/dream` that renders the store's last dream run report (`dreaming/last-run.md`) as rendered markdown, with the shared navigation marking the Dream entry as current. It SHALL read the report through the same memory-root sandbox as the Reader, and SHALL offer no operation that modifies memory.

#### Scenario: The last run report is rendered

- **WHEN** the store holds `dreaming/last-run.md` and the user opens `/`
- **THEN** its markdown is rendered on the Dream screen and the navigation marks Dream as current

#### Scenario: The report address is stable

- **WHEN** the user opens `/dream` or reloads it
- **THEN** the same report is shown again

#### Scenario: The report links open the documents they name

- **WHEN** the report links to a proposed document under `dreaming/findings/` and the user follows it
- **THEN** the Reader opens that document, resolved through the same memory-root rules as any other document link

#### Scenario: A run updates the report live

- **WHEN** a dream run rewrites `dreaming/last-run.md` while the Dream screen is open
- **THEN** the screen shows the new report within a few seconds without the user reloading

#### Scenario: The screen stays read-only

- **WHEN** the Dream screen is shown
- **THEN** no memory file or version record is created, changed, or deleted
