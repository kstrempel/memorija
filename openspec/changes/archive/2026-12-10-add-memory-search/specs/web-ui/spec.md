# Spec Delta

## MODIFIED Requirements

### Requirement: Viewer presents each screen at its own address

The viewer SHALL serve four screens at distinct addresses: Changes, Files, Search, and the Reader (a single memory file). It SHALL show a shared navigation offering the Changes, Files, and Search screens and marking the one in view, and `/` SHALL show the Changes screen. The Reader SHALL have no navigation entry: it is opened from a change, a file, or a search result, and its own back link returns to the screen it was opened from.

#### Scenario: Each screen has its own address

- **WHEN** the user opens the Changes, Files, Search, or Reader address
- **THEN** that screen is shown, and the shared navigation marks the Changes, Files, and Search screens as current when they are open

#### Scenario: The navigation offers no Reader entry

- **WHEN** any screen is shown
- **THEN** the shared navigation offers the Changes, Files, and Search screens and no Reader entry

#### Scenario: The Reader is opened from a change or a file

- **WHEN** the user selects a change or a file entry
- **THEN** the Reader is shown at that file, with the shared navigation marking no entry as current

#### Scenario: The Reader is opened from a search result

- **WHEN** the user selects a search result
- **THEN** the Reader is shown at that file, and its back link returns to the search screen with the query intact

#### Scenario: Root address lands on Changes

- **WHEN** the user opens `/` without any other address detail
- **THEN** the Changes screen is shown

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

### Requirement: Viewer offers semantic search

The viewer SHALL offer a query control that finds memory files by meaning and
SHALL show the matching files ranked by similarity, each with its path, its
description when it has one, and an excerpt of its content. Selecting a result
SHALL open that file in the Reader.

#### Scenario: Searching from the viewer

- **WHEN** the user enters a query describing a topic a memory file covers
- **THEN** the matching files are listed, ranked, each with its path and an excerpt, and the query is carried in the address so a reload keeps the results

#### Scenario: A result opens the file

- **WHEN** the user selects a search result
- **THEN** the Reader opens that file at its latest version, as it does from the Files and Changes screens

#### Scenario: A query with no match

- **WHEN** the query matches no memory file
- **THEN** the results area shows a clear empty state rather than an error

#### Scenario: The first search builds the index

- **WHEN** the user searches before the index exists and the model must be fetched
- **THEN** the viewer reports that the index is being prepared and shows results once it is ready, rather than failing

### Requirement: Search keeps the viewer read-only and same-origin

The search surface SHALL NOT create, change, or delete any memory file or version
record, SHALL keep the Content-Security-Policy as strict as the rest of the
viewer, and SHALL request nothing from a third-party origin.

#### Scenario: No memory is changed

- **WHEN** the user searches, whatever the server does to the derived index
- **THEN** no memory file or version record is created, changed, or deleted

#### Scenario: The policy stays as it was

- **WHEN** the search surface is loaded
- **THEN** script stays restricted to the viewer's own origin, inline script stays forbidden, and no third-party source is requested
