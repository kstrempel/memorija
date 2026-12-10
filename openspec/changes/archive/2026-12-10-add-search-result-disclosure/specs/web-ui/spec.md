# Spec Delta

## MODIFIED Requirements

### Requirement: Viewer offers semantic search

The viewer SHALL offer a query control that finds memory files by meaning and
SHALL show the matching files ranked by similarity, each with its path, its
description when it has one, and a short excerpt of its content. Each result
SHALL carry the full text of its matching chunk and SHALL offer a disclosure
that unfolds that chunk beneath the row; selecting the result's path SHALL open
that file in the Reader.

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

#### Scenario: A result unfolds its matching chunk

- **WHEN** the user activates a result's disclosure control
- **THEN** the full text of that result's matching chunk is shown beneath the row, with its line range, while the collapsed row keeps its short excerpt

#### Scenario: Space unfolds the selected result

- **WHEN** a result is selected on the Search screen and the user presses Space
- **THEN** that result's matching chunk toggles open or closed

#### Scenario: The path still opens the Reader

- **WHEN** the user activates a result's path rather than its disclosure control
- **THEN** the Reader opens that file, as before

#### Scenario: A result with no chunk text

- **WHEN** a result's matching chunk text is unavailable
- **THEN** the disclosure shows a clear empty state rather than an error

### Requirement: Keyboard shortcuts drive the viewer

The viewer SHALL provide keyboard shortcuts, ignored while a text field, select, or editable element has focus and while Control, Alt, or Meta is held. `1` and `2` switch screens; `s` opens settings; `?` opens the shortcuts help; Arrow Down and Arrow Up move the row cursor through the current list — the Changes feed, the Files index, or the Search results; Arrow Right opens the focused row; and Arrow Left leaves the Reader for the list it came from. With the path filter focused, the arrows leave the filter and move the row cursor.

#### Scenario: Number keys switch screens

- **WHEN** the user presses `1` with no editable element focused
- **THEN** the Changes screen is shown, and pressing `2` shows the Files screen

#### Scenario: Settings shortcut

- **WHEN** the user presses `s` with no editable element focused
- **THEN** the settings dialog opens

#### Scenario: Row cursor moves through the list

- **WHEN** the user presses Arrow Down or Arrow Up on a list screen
- **THEN** the next or previous row gains focus — the first or last row when no row is focused — and is scrolled into view

#### Scenario: Row cursor moves through search results

- **WHEN** the Search screen shows results and the user presses Arrow Down or Arrow Up
- **THEN** the next or previous result gains focus — the first or last result when none is focused — and is scrolled into view

#### Scenario: Arrows leave the path filter

- **WHEN** the path filter has focus on a list screen and the user presses Arrow Down or Arrow Up
- **THEN** the filter loses focus, the first or last row gains focus, and the filter's text is unchanged

#### Scenario: Arrow Left leaves the Reader

- **WHEN** the Reader is shown and the user presses Arrow Left
- **THEN** the list the file was opened from is shown again

#### Scenario: Arrow Right opens the focused row

- **WHEN** a row has focus on a list screen and the user presses Arrow Right
- **THEN** the Reader opens that file

#### Scenario: Typing is never hijacked

- **WHEN** a text field, select, or editable element has focus and the user types one of the shortcut keys
- **THEN** the character is entered in that element and the shortcut does not fire

#### Scenario: Modifier combinations are ignored

- **WHEN** the user presses a shortcut key while Control, Alt, or Meta is held
- **THEN** the shortcut does not fire
