# Spec Delta

## MODIFIED Requirements

### Requirement: Viewer presents each screen at its own address

The viewer SHALL serve three screens at distinct addresses: Changes, Files, and the Reader (a single memory file). It SHALL show a shared navigation offering the Changes and Files screens and marking the one in view, and `/` SHALL show the Changes screen. The Reader SHALL have no navigation entry: it is opened from a change or a file entry, and its own back link returns to the screen it was opened from.

#### Scenario: Each screen has its own address

- **WHEN** the user opens the Changes, Files, or Reader address
- **THEN** that screen is shown, and the shared navigation marks the Changes and Files screens as current when they are open

#### Scenario: The navigation offers no Reader entry

- **WHEN** any screen is shown
- **THEN** the shared navigation offers the Changes and Files screens and no Reader entry

#### Scenario: The Reader is opened from a change or a file

- **WHEN** the user selects a change or a file entry
- **THEN** the Reader is shown at that file, with the shared navigation marking no entry as current

#### Scenario: Root address lands on Changes

- **WHEN** the user opens `/` without any other address detail
- **THEN** the Changes screen is shown

#### Scenario: Reload and history restore the screen

- **WHEN** the user reloads the browser, or moves back and forward in its history
- **THEN** the previously shown screen is shown again with the same filters and file selection

#### Scenario: Unknown screen address

- **WHEN** the user opens an address the viewer does not serve
- **THEN** a clear not-found screen is shown with a way back to Changes, not a bare error

#### Scenario: Reader returns to its origin

- **WHEN** the user follows the Reader's back link
- **THEN** the screen the file was opened from is shown again

## ADDED Requirements

### Requirement: Files screen introduces the index in plain language

The Files screen SHALL show a short, plain-language introduction above the index saying it holds every memory file, without implementation terms such as "memory directory" or "recorded changes".

#### Scenario: The index has a plain-language intro

- **WHEN** the Files screen is shown
- **THEN** a one-line introduction above the list says it holds every file in the memory, in plain wording

#### Scenario: The empty index stays plain

- **WHEN** the memory root holds no memory files
- **THEN** the Files screen shows a plain-language empty state without implementation terms

### Requirement: Keyboard shortcuts drive the viewer

The viewer SHALL provide keyboard shortcuts, ignored while a text field, select, or editable element has focus and while Control, Alt, or Meta is held. `1` and `2` switch screens; `s` opens settings; `?` opens the shortcuts help; Arrow Down and Arrow Up move the row cursor through the current list; Arrow Right opens the focused row; and Arrow Left leaves the Reader for the list it came from. With the path filter focused, the arrows leave the filter and move the row cursor.

#### Scenario: Number keys switch screens

- **WHEN** the user presses `1` with no editable element focused
- **THEN** the Changes screen is shown, and pressing `2` shows the Files screen

#### Scenario: Settings shortcut

- **WHEN** the user presses `s` with no editable element focused
- **THEN** the settings dialog opens

#### Scenario: Row cursor moves through the list

- **WHEN** the user presses Arrow Down or Arrow Up on a list screen
- **THEN** the next or previous row gains focus — the first or last row when no row is focused — and is scrolled into view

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

### Requirement: Shortcuts help overlay lists every shortcut

The viewer SHALL offer a help overlay that lists its keyboard shortcuts, opened with `?` or from a visible control in the header, and dismissed with a close control, Escape, or a click outside it, returning focus to the control that opened it.

#### Scenario: Opens with the question mark

- **WHEN** the user presses `?` with no editable element focused
- **THEN** the shortcuts help overlay opens

#### Scenario: Opens from the header control

- **WHEN** the user activates the header's shortcuts control
- **THEN** the same help overlay opens

#### Scenario: Every shortcut is listed

- **WHEN** the help overlay is open
- **THEN** it lists the viewer's shortcuts, including `/`, `1` and `2`, `s`, `?`, the arrow keys, `c`, and Escape

#### Scenario: Dismisses and returns focus

- **WHEN** the user activates the close control, presses Escape, or clicks outside the overlay
- **THEN** it closes and focus returns to the control that opened it

### Requirement: Reader copies the shown markdown with a shortcut

While the Reader shows content, pressing `c` SHALL copy the shown version's raw markdown exactly as the copy control does, and SHALL be ignored while an editable element has focus or when no content is shown.

#### Scenario: c copies the shown version

- **WHEN** the Reader shows a file or a recorded version and the user presses `c`
- **THEN** that version's raw markdown is placed on the clipboard

#### Scenario: c does nothing without content

- **WHEN** the Reader shows a missing file, an unreadable file, or no file selected and the user presses `c`
- **THEN** nothing is copied and no error is shown

#### Scenario: c inside a field types the character

- **WHEN** an editable element has focus and the user types `c`
- **THEN** the character is entered and the copy shortcut does not fire

### Requirement: Reader returns to the list with the cursor restored

The Reader SHALL return to the list it was opened from when the user follows its back link or presses Arrow Left, SHALL preserve that list's filter, and SHALL restore the row cursor to the row that was opened.

#### Scenario: Arrow Left restores the row cursor

- **WHEN** the Reader was opened from a list row and the user presses Arrow Left
- **THEN** the origin list is shown with the same filter and that row focused again

#### Scenario: The back link restores the row cursor

- **WHEN** the Reader was opened from a list row and the user follows its back link
- **THEN** the origin list is shown with the same filter and that row focused again

#### Scenario: Opened without a list row

- **WHEN** the Reader is opened directly, with no list row behind it, and the user presses Arrow Left or follows the back link
- **THEN** the origin screen named by `from` is shown without a restored row and without an error
