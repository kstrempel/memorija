# web-ui Specification

## Purpose

Provides a local, read-only web viewer for the memory files: it turns the version store's change log into a live-updating page where each change and each memory file can be read as rendered HTML, without any ability to modify memories.

## Requirements

### Requirement: Web subcommand starts a read-only viewer

The binary SHALL accept a `web` subcommand that starts a local web server serving a read-only viewer of the memory root and blocks until the server stops. The viewer SHALL offer no operation that modifies memory files or version records.

#### Scenario: Viewer starts and prints its address

- **WHEN** the user runs `memorija web`
- **THEN** a web server starts on the default local address, the standard error output shows the URL of the main page, and the server keeps running until interrupted

#### Scenario: Viewer is read-only over HTTP

- **WHEN** an HTTP request asks the server to change, create, or delete any memory file or version record
- **THEN** no such operation exists and no file under the memory root or version store is modified

### Requirement: Browser opens automatically

When the web server starts, it SHALL attempt to open the main page in the system's default web browser, and SHALL print the URL to the standard error output regardless of whether the browser could be opened.

#### Scenario: Browser opens on demand

- **WHEN** the server starts on a machine with a default browser available
- **THEN** the main page opens in that browser and the URL is also printed

#### Scenario: No-open flag

- **WHEN** the user passes `--no-open` to the `web` subcommand
- **THEN** no browser is launched and the URL is printed

### Requirement: Web server binding follows the MCP HTTP posture

The `web` subcommand SHALL bind to `127.0.0.1` by default and SHALL accept a `--port <number>` option defaulting to 8081 and a `--host <address>` option. It SHALL print a warning to the standard error output when the host is not a loopback address, and SHALL exit with a non-zero code and a clear message when the address cannot be bound.

#### Scenario: Default port does not clash with MCP HTTP

- **WHEN** `memorija serve --http` is already running on port 8080 and the user runs `memorija web` with defaults
- **THEN** the web viewer starts successfully on port 8081

#### Scenario: Non-loopback bind warns

- **WHEN** the user passes `--host 0.0.0.0`
- **THEN** the server starts and a warning about unauthenticated access from the network is printed

#### Scenario: Unbindable address fails clearly

- **WHEN** the configured port is already in use
- **THEN** the process exits non-zero with an error naming the address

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

### Requirement: Changes screen filters recorded activity

The Changes screen SHALL let the user restrict the feed to a rolling timespan and to a file-path filter, and SHALL carry the chosen filters in the address so a reload keeps them.

#### Scenario: Timespan filter

- **WHEN** the user chooses a timespan such as 24 hours, 7 days, or all
- **THEN** only changes recorded in that window are listed, and the address records the choice

#### Scenario: Path filter

- **WHEN** the user types part of a file path into the filter
- **THEN** only changes for paths containing that text are listed, and the address records the filter

#### Scenario: Filter matches nothing

- **WHEN** the active filters match no recorded change
- **THEN** the feed shows a clear empty state for the filters rather than an error

### Requirement: Files screen shows per-file metadata

The Files screen SHALL show, for each file, its description when it has one, its line count, its latest recorded version, and one timestamp. A file with recorded history SHALL show the time of its last recorded change; a file with no record SHALL show the time it was created, taken from the filesystem's creation time, falling back to its last-modified time when no creation time is available.

#### Scenario: Metadata for a recorded file

- **WHEN** the Files screen lists a file with recorded versions
- **THEN** its line count, latest version, and last change time are shown alongside its path, and no separate created time

#### Scenario: Metadata for a file without history

- **WHEN** the Files screen lists a file with no recorded versions
- **THEN** it is listed with its line count and its created time taken from the filesystem, and no version or last change time

#### Scenario: A file without a filesystem creation time still shows a time

- **WHEN** the platform or filesystem provides no creation time for a file
- **THEN** the file's last-modified time is shown as its created time rather than no time

#### Scenario: A described file shows its description

- **WHEN** the Files screen lists a file whose latest version carries a description
- **THEN** the description is shown alongside the path, muted, without crowding the line count, version, and timestamp

#### Scenario: An undescribed file shows no description

- **WHEN** the Files screen lists a file with no description
- **THEN** it is listed with its path, line count, version, and timestamp only, with no empty description line

### Requirement: Files screen filters by path

The Files screen SHALL let the user narrow the list with a text filter matched against file paths.

#### Scenario: Filter narrows the list

- **WHEN** the user types part of a path into the Files filter
- **THEN** only files whose path contains that text are listed

#### Scenario: Clearing the filter restores the list

- **WHEN** the user clears the filter
- **THEN** every memory file is listed again

### Requirement: Path filters focus with a slash shortcut

The Changes and Files screens SHALL focus their path filter when the user presses `/` while no text field, select, or editable element has focus, and SHALL ignore the shortcut while Control, Alt, or Meta is held. The Changes screen SHALL show a visible hint that `/` focuses the filter, and pressing Escape in the focused filter SHALL release focus without changing the filter.

#### Scenario: Slash focuses the filter on Changes

- **WHEN** the Changes screen is open, no editable element has focus, and the user presses `/`
- **THEN** the path filter gains focus and subsequent typing enters text into it, while the slash itself is not entered

#### Scenario: Slash focuses the filter on Files

- **WHEN** the Files screen is open, no editable element has focus, and the user presses `/`
- **THEN** the Files path filter gains focus and subsequent typing narrows the list

#### Scenario: Typing a slash inside a field is untouched

- **WHEN** any text field, including the path filter itself, has focus and the user types `/`
- **THEN** the character is entered in that field and the shortcut does not fire

#### Scenario: Escape releases the focused filter

- **WHEN** the path filter has focus and the user presses Escape
- **THEN** the filter loses focus and its current text and the listed results are unchanged

#### Scenario: The hint names the shortcut

- **WHEN** the Changes screen is shown
- **THEN** a visible hint tells the user that pressing `/` focuses the filter

### Requirement: Reader browses a file's versions

The Reader SHALL render a file at its latest version by default and SHALL offer the file's recorded versions for selection. A selected past version SHALL be visibly marked as historical and SHALL offer a return to the latest version.

#### Scenario: Version strip from recorded history

- **WHEN** the Reader opens a file with recorded versions
- **THEN** its recorded versions are offered for selection, with the latest one selected

#### Scenario: A version control names its change

- **WHEN** a version offered for selection carries a message
- **THEN** that version's control names the message when the user inspects it, and a version without a message shows its cause and change size instead

#### Scenario: Past version is rendered

- **WHEN** the user selects a past version
- **THEN** the file's content as of that version is rendered, and the screen marks it as a past version with a way back to the latest

#### Scenario: Returning to the latest version

- **WHEN** the user follows the return-to-latest action from a past version
- **THEN** the file's current content is rendered and no past-version marking remains

#### Scenario: Change row opens that version

- **WHEN** the user selects a change in the Changes screen
- **THEN** the Reader opens that file at the version the change recorded

#### Scenario: File without recorded history

- **WHEN** the Reader opens a file with no recorded versions
- **THEN** its current content is rendered and no version strip is offered

### Requirement: Main page shows the changes feed newest first

The Changes screen SHALL show one row per memory file that has a recorded change in the selected timespan, ordered by most recent change, newest first, instead of one row per change. Each row SHALL show the file's path, its current description when it has one, its latest version, and its last-change time, and SHALL offer a disclosure that unfolds the file's changes. A memory file the store has no record of SHALL appear as a `new` entry with a static marker. The feed SHALL NOT be grouped by day.

#### Scenario: Feed reflects recorded changes

- **WHEN** the version store contains several recorded changes for a file and one for another
- **THEN** the Changes screen shows one row per file, newest change first, and no day headings

#### Scenario: A file's several edits are one row

- **WHEN** a file has three recorded changes
- **THEN** the feed shows one row for it, not three rows

#### Scenario: Unrecorded file appears as a new entry

- **WHEN** the memory root contains a file that has no version record and the Changes screen is shown
- **THEN** the feed lists it as a `new` entry with its path, its filesystem date, and its size, ordered among the files by that date

#### Scenario: A new entry opens the file's current content

- **WHEN** the user selects a `new` entry
- **THEN** the Reader opens that file at its current content and offers no version strip

#### Scenario: A row opens the latest version

- **WHEN** the user selects a file's row rather than its disclosure
- **THEN** the Reader opens that file at its latest version

#### Scenario: A described file shows its description in the feed

- **WHEN** the Changes screen lists a file that has a description
- **THEN** the file's current description is shown under its path, muted, without crowding the version and time

#### Scenario: An undescribed file shows no description line

- **WHEN** the Changes screen lists a file that has no description
- **THEN** its row shows its path, version, and time only, with no empty description line

#### Scenario: Fresh machine shows an empty state

- **WHEN** the version store contains no records and the memory root contains no files
- **THEN** the Changes screen shows an empty-state message instead of a feed and no error

### Requirement: Each file has a stable URL

Selecting a change or a file SHALL show it in the Reader at its own address carrying the file path and, when one was chosen, the version, so reloading that address after a browser restart returns to the same file and version. The former `/?path=<file>` address SHALL keep resolving to the same Reader view.

#### Scenario: Navigation to a file and back

- **WHEN** the user opens a file from a list and then reloads the browser
- **THEN** the same file's rendered content is shown at the same address

#### Scenario: Versioned address is stable

- **WHEN** the user opens a past version of a file and reloads the browser
- **THEN** that same past version is shown again

#### Scenario: Legacy file address still works

- **WHEN** the user opens an existing `/?path=<file>` bookmark
- **THEN** the Reader shows that file, the same view as its current address

#### Scenario: Unknown or missing file

- **WHEN** the viewer is asked for a file that does not exist in the memory root
- **THEN** the page shows a clear not-found message rather than an error page or a wrong file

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

### Requirement: File access stays inside the memory root

The viewer SHALL NOT serve any file outside the memory root: a requested path that escapes the root by traversal or by following a symbolic link outside it SHALL be refused with a clear error, reusing the same path-safety rules as the rest of the tool.

#### Scenario: Traversal outside the root is refused

- **WHEN** a request asks for a path such as `/memories/../secrets.txt` or a path whose symlink resolves outside the root
- **THEN** the request is refused with a clear error and no content outside the root is served

### Requirement: Rendered markdown cannot execute scripts

When rendering memory file content as HTML, the viewer SHALL escape embedded HTML so that content in a memory file cannot execute script in the browser. A drawn diagram SHALL inherit that guarantee even though drawing may add inline style to the page.

#### Scenario: Memory file contains raw HTML

- **WHEN** a memory file contains markup such as a `<script>` tag
- **THEN** the page displays it as text and no script runs

#### Scenario: Inline styles do not open a script path

- **WHEN** the page carries the inline style a drawn diagram produced
- **THEN** no inline script or event handler in the page can run, and memory content still cannot introduce markup of its own

### Requirement: All-files index shows every memory file

The Files screen SHALL list every memory file in the memory root, grouped by its directory and ordered by path, including every file regardless of whether it has recorded changes in the version store.

#### Scenario: Index lists files without change history

- **WHEN** the memory root contains files that have no records in the version store alongside files that do
- **THEN** the list shows all of those files by path, not only the ones with recorded changes

#### Scenario: Index is sorted and stable

- **WHEN** the list is rendered
- **THEN** files are grouped under their directories in path order, and reloading the page returns the same ordering

#### Scenario: Fresh machine shows an empty index

- **WHEN** the memory root contains no memory files (or does not exist)
- **THEN** the Files screen shows an empty-state message instead of an error

### Requirement: Index entries open the rendered file view

Selecting an entry in the Files screen SHALL open that file in the Reader at its latest recorded version, or its current content when it has no recorded version.

#### Scenario: Index navigation reaches the same view

- **WHEN** the user selects a file in the Files screen
- **THEN** the Reader shows the file's rendered content at its own address, indistinguishable from opening it through a change

#### Scenario: File without history opens its current content

- **WHEN** the user selects a file that has no recorded versions
- **THEN** the Reader shows its current content and offers no version strip

### Requirement: Index stays current without manual reload

While the Files screen is open, the viewer SHALL update the list when files appear in or disappear from the memory root, without the user reloading the page.

#### Scenario: New file appears while the page is open

- **WHEN** a memory file is created in the memory root while the Files screen is open
- **THEN** the list gains that file within a few seconds without user action

#### Scenario: Removed file disappears from the index

- **WHEN** a memory file is deleted from the memory root while the Files screen is open
- **THEN** the list no longer shows that file within a few seconds without user action

### Requirement: Viewer offers light and dark appearances

The viewer SHALL render every screen in either a light or a dark appearance. Text, backgrounds, borders, links, muted text, and the change-size colours SHALL stay legible and distinguishable in both appearances.

#### Scenario: Each screen renders in both appearances

- **WHEN** the viewer shows the Changes, Files, Reader, not-found, or empty state in the light appearance and again in the dark appearance
- **THEN** every screen is fully styled in both, with no unstyled or light-only region

#### Scenario: Rendered markdown follows the appearance

- **WHEN** the Reader shows markdown that contains a heading, a code block, and a table in the dark appearance
- **THEN** those elements use dark-appropriate text, background, and border colours rather than the light palette

#### Scenario: Change-size colours stay distinguishable

- **WHEN** the Changes screen lists an added and a removed line count in either appearance
- **THEN** both counts are visible against the row background and remain distinguishable from each other

### Requirement: Appearance follows the system preference by default

Without an explicit choice, the viewer SHALL match the operating system's or browser's light or dark preference, and SHALL follow a change to that preference while a screen is open without a reload.

#### Scenario: First visit on a dark system

- **WHEN** the viewer is opened in a browser whose preferred appearance is dark and no appearance was chosen in that browser
- **THEN** the viewer is shown in the dark appearance

#### Scenario: First visit on a light system

- **WHEN** the viewer is opened in a browser whose preferred appearance is light and no appearance was chosen in that browser
- **THEN** the viewer is shown in the light appearance

#### Scenario: System preference changes while the page is open

- **WHEN** the system preference switches from light to dark while a screen is open and no explicit choice was made in that browser
- **THEN** the open screen switches to the dark appearance without a reload

### Requirement: Appearance control offers Light, Dark, and System

The settings dialog SHALL present the three appearance choices — Light, Dark, and System — as labelled controls with accessible names and a pressed state. The control SHALL be available on every screen, and no separate status readout of the appearance in effect SHALL be shown.

#### Scenario: Control is present on every screen

- **WHEN** the user opens the Changes, Files, Reader, or not-found screen and then the settings dialog
- **THEN** the three labelled appearance choices are part of the dialog, each names its choice to assistive technology, and the active choice is marked

#### Scenario: Choosing an appearance applies immediately

- **WHEN** the user chooses Light or Dark in the dialog
- **THEN** the visible screen switches to that appearance at once, that choice is marked as active, and the dialog stays open

#### Scenario: Choosing System returns to the OS preference

- **WHEN** the user chooses System after having chosen Light or Dark
- **THEN** the viewer matches the browser's current preferred appearance, follows it from then on, and marks System as active

### Requirement: Explicit appearance choice is remembered per browser

An explicit appearance choice SHALL persist across reloads and later visits in the same browser. It SHALL be stored in the browser only and SHALL NOT be written to the server, the memory root, or the version store.

#### Scenario: Reload keeps the chosen appearance

- **WHEN** the user chooses Dark and then reloads the page or restarts the viewer
- **THEN** the viewer opens in the dark appearance without briefly using the other one

#### Scenario: Another browser starts from the system preference

- **WHEN** the viewer is opened in a browser or profile that has no stored choice
- **THEN** it follows the system preference rather than a choice made elsewhere

#### Scenario: Browser storage is unavailable

- **WHEN** the browser refuses or discards the stored choice
- **THEN** the viewer still offers the control, applies choices for the current page, and falls back to the system preference on the next visit

#### Scenario: The viewer stays read-only

- **WHEN** the user changes the appearance
- **THEN** no memory file or version record is created, changed, or deleted

### Requirement: Settings dialog holds the viewer's settings

The shared header SHALL present a settings control on every screen that opens a modal dialog containing the viewer's settings. The dialog SHALL dismiss on its close control, on Escape, or on a click outside it, and SHALL return focus to the control that opened it.

#### Scenario: Settings are reachable from every screen

- **WHEN** the user opens the Changes, Files, Reader, empty, or not-found screen
- **THEN** the settings control is part of the shared header, names what it opens for assistive technology, and opens the same dialog

#### Scenario: The dialog dismisses without changing anything

- **WHEN** the dialog is open and the user activates Close, presses Escape, or clicks outside the dialog
- **THEN** the dialog closes and the visible screen is unchanged except for the settings that were already applied

#### Scenario: Focus returns to the control that opened the dialog

- **WHEN** the user closes the dialog with the keyboard
- **THEN** focus is on the settings control in the header, not on the page body

### Requirement: Page width is adjustable

The settings dialog SHALL offer a page-width control that sets the width of the content shell as a continuous value between a comfortable minimum and the full window width, defaulting to a mid-range width. The chosen width SHALL be remembered per browser and SHALL never be sent to the server or written to the memory root or the version store.

#### Scenario: Adjusting the width applies at once

- **WHEN** the user moves the page-width control
- **THEN** the shell widens or narrows immediately, the dialog stays open, and the visible screen keeps its filters, scroll position, and selected file without a reload

#### Scenario: Width is remembered per browser

- **WHEN** the user sets a width and then reloads the page or restarts the viewer
- **THEN** the page opens at that width without first painting at another one

#### Scenario: Another browser starts from the default

- **WHEN** the viewer is opened in a browser or profile with no stored width
- **THEN** it uses the default mid-range width rather than a width chosen elsewhere

#### Scenario: Smallest setting stops at the layout minimum

- **WHEN** the user chooses the smallest width
- **THEN** the shell stops at a width where the change and file rows still keep their columns instead of narrowing further

#### Scenario: Rendered files keep a readable measure

- **WHEN** the user widens the shell and opens a file in the Reader
- **THEN** prose lines stop growing at a readable measure, while tables, code blocks, and the list screens use the available width

#### Scenario: The viewer stays read-only

- **WHEN** the user changes the width
- **THEN** no memory file or version record is created, changed, or deleted

### Requirement: Reader draws Mermaid diagrams

The Reader SHALL draw a fenced code block whose info string is `mermaid` as an SVG diagram wherever it renders a memory file's markdown — in the current content and in every recorded version. Every other code block SHALL render exactly as before, as escaped source text.

#### Scenario: A diagram in the current content

- **WHEN** the Reader renders a file containing a ` ```mermaid ` block with a valid flowchart
- **THEN** the block is shown as a drawn diagram, in place of its source text, inside the rendered file

#### Scenario: A diagram in a past version

- **WHEN** the user selects a recorded version whose content contains a Mermaid block
- **THEN** that version's diagram is drawn, and the screen still marks the version as historical

#### Scenario: Other code blocks are untouched

- **WHEN** a file contains a fenced block with a language other than `mermaid`, or a plain code block
- **THEN** it stays a code block with its language class and source text, and no diagram is drawn for it

#### Scenario: Inline code and prose are untouched

- **WHEN** a file mentions the word `mermaid` in prose or in inline code without a `mermaid` fence
- **THEN** nothing on the page is turned into a diagram

#### Scenario: A file with several diagrams

- **WHEN** one file contains two or more `mermaid` blocks with different diagram types
- **THEN** each block is drawn as its own diagram, in the order the blocks appear

### Requirement: An undrawable diagram keeps its source

When a Mermaid block's content is invalid, unsupported, or too large to draw, the Reader SHALL keep that block's source visible and readable and SHALL mark it as not drawn. A failed diagram SHALL NOT become an error page, SHALL NOT hide the rest of the file, and SHALL NOT stop the file's other diagrams from being drawn.

#### Scenario: Invalid diagram source

- **WHEN** the Reader renders a `mermaid` block whose source does not parse
- **THEN** the block's source remains visible with a note that the diagram could not be drawn, and the rest of the file still renders

#### Scenario: One bad diagram among good ones

- **WHEN** a file contains one invalid and one valid `mermaid` block
- **THEN** the valid block is drawn and the invalid one keeps its source with the note

#### Scenario: The fallback is readable

- **WHEN** a diagram has fallen back to its source
- **THEN** the source keeps the formatting of a code block in both appearances, rather than appearing as unstyled text

### Requirement: Diagrams follow the viewer appearance

A drawn diagram SHALL use colours and type legible in the appearance in effect, and SHALL be redrawn in the matching appearance when the user changes it, without reloading, rebuilding the Reader, or losing the shown file, version, scroll position, or the settings dialog's open state.

#### Scenario: Diagram in the light appearance

- **WHEN** the viewer is in the light appearance and the Reader shows a diagram
- **THEN** its text and shapes are drawn against light-appropriate colours

#### Scenario: Diagram in the dark appearance

- **WHEN** the viewer is in the dark appearance and the Reader shows a diagram
- **THEN** its text and shapes are drawn against dark-appropriate colours, not the light palette

#### Scenario: Appearance changes while a diagram is shown

- **WHEN** the user chooses the other appearance while the Reader shows a diagram
- **THEN** the diagram is redrawn to match, the shown version and scroll position stay as they were, and the settings dialog stays open

#### Scenario: System preference changes while a diagram is shown

- **WHEN** the viewer follows the system preference and that preference flips while a diagram is shown
- **THEN** the diagram is redrawn to match without a reload

### Requirement: Diagrams stay inside the page

A diagram SHALL NOT widen the content shell, push the page sideways, or overflow outside its file content area. A diagram wider than the available measure SHALL scale down to it and SHALL remain reachable at its full size inside its own scrolling frame. A diagram smaller than the measure SHALL be drawn at its natural size rather than stretched.

#### Scenario: A wide diagram at the smallest page width

- **WHEN** the user selects the smallest page width and opens a file with a wide diagram
- **THEN** the page keeps that width, no horizontal page scrollbar appears, and the diagram can be inspected by scrolling within its own frame

#### Scenario: A small diagram is not stretched

- **WHEN** a file's diagram is narrower than the reading measure
- **THEN** it is drawn at its natural size and left-aligned, not scaled up

#### Scenario: Diagram text stays legible

- **WHEN** a diagram is scaled down to fit the measure
- **THEN** it is not shrunk below the point where its labels become unreadable, and the frame offers the full-size view instead

### Requirement: Diagram support loads only when a diagram is present

The viewer SHALL request the diagram renderer only after it renders a file that actually contains a `mermaid` block, and SHALL take that renderer from its own origin. A screen or file without a diagram SHALL make no diagram-renderer request. If the renderer cannot be fetched or started, diagrams SHALL fall back to their source as a failed diagram does, and the rest of the page SHALL keep working.

#### Scenario: A file without a diagram

- **WHEN** the Reader opens a file with no `mermaid` block
- **THEN** no diagram-renderer request is made and the page behaves exactly as before

#### Scenario: The renderer comes from the viewer's origin

- **WHEN** a file with a diagram is opened
- **THEN** the renderer is fetched from the viewer's own address and nothing is requested from a third-party host

#### Scenario: The renderer is unavailable

- **WHEN** the renderer cannot be fetched or fails to start
- **THEN** every diagram on the page shows its source with the not-drawn note, and the rest of the file renders normally

#### Scenario: The viewer stays offline-capable

- **WHEN** the machine has no network access and a file with a diagram is opened
- **THEN** the diagram is drawn as usual

### Requirement: Diagram content cannot run code or reach the network

A diagram's source SHALL be treated as data, never as page markup or script: labels, titles, links, and directives in it SHALL NOT execute script, open a page, or navigate the viewer. Drawing a diagram SHALL NOT make any network request beyond the viewer's own renderer asset. The page's Content-Security-Policy SHALL continue to forbid inline and third-party script.

#### Scenario: Script in a diagram label

- **WHEN** a `mermaid` block contains markup such as `<script>` or an event-handler attribute in a node label
- **THEN** it is drawn as literal text or the diagram falls back to source, and no script runs

#### Scenario: Click directives and links

- **WHEN** a `mermaid` block contains `click` directives or `href` links in nodes
- **THEN** nodes are not clickable and nothing navigates away, opens a window, or loads a URL

#### Scenario: Remote resources in a diagram

- **WHEN** a `mermaid` block tries to reference a remote image, font, or stylesheet
- **THEN** nothing is fetched over the network and the diagram renders without it

#### Scenario: The policy stays script-strict

- **WHEN** any screen address is requested
- **THEN** the response's policy allows script only from the viewer's own origin, forbids inline script and inline event handlers, and permits inline styles only for drawing

### Requirement: Viewer paths use forward slashes

Every path the viewer reports for a memory file — an index entry, a change row, or a Reader address — SHALL use `/` between segments on every platform, and SHALL round-trip: taking a path the viewer shows and asking for that file SHALL open the same file and its history.

#### Scenario: The Files index on Windows

- **WHEN** the Files screen lists a root holding `projects/alpha/notes.txt` on Windows
- **THEN** the entry's path is `projects/alpha/notes.txt`, not a backslash spelling

#### Scenario: An index entry opens its file

- **WHEN** a person selects that nested entry
- **THEN** the Reader opens the file at its address and shows its content and recorded versions

#### Scenario: A change row names the same file

- **WHEN** the changes feed shows a change to that file
- **THEN** the row's path matches the index entry's path exactly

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

### Requirement: Files screen introduces the index in plain language

The Files screen SHALL show a short, plain-language introduction above the index saying it holds every memory file, without implementation terms such as "memory directory" or "recorded changes".

#### Scenario: The index has a plain-language intro

- **WHEN** the Files screen is shown
- **THEN** a one-line introduction above the list says it holds every file in the memory, in plain wording

#### Scenario: The empty index stays plain

- **WHEN** the memory root holds no memory files
- **THEN** the Files screen shows a plain-language empty state without implementation terms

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

### Requirement: A file's disclosure unfolds its version timeline

On the Changes and Files screens, a file's disclosure control SHALL unfold that file's recorded changes as a timeline, newest first: version, time, cause, change size, message, and the description when that version changed it, the latest version marked current. The control SHALL be keyboard-operable, and Space SHALL toggle the selected row's timeline. The control SHALL NOT prevent the path from opening the Reader, and a file with no recorded version SHALL show a static marker instead.

#### Scenario: Unfolding a file's timeline

- **WHEN** the user activates the disclosure control on a file with three versions
- **THEN** the panel lists those versions newest first, each with version, time, cause, change size, and message, the latest marked current

#### Scenario: The message appears in the timeline

- **WHEN** a version in the timeline carries a message
- **THEN** that row shows the message, and a version without one shows no message

#### Scenario: A single-version file still unfolds

- **WHEN** the user activates the disclosure control on a file with one version
- **THEN** the panel shows that version with its time, cause, change size, and message

#### Scenario: The description appears in the timeline

- **WHEN** a version in the timeline changed the file's description
- **THEN** that row shows the description, and versions that left it unchanged show none

#### Scenario: The path still opens the Reader

- **WHEN** the user activates the file's path rather than the disclosure control
- **THEN** the Reader opens at the file's latest version, as before

#### Scenario: Keyboard operation

- **WHEN** the disclosure control has focus and the user presses Enter or Space
- **THEN** the timeline toggles open or closed

#### Scenario: Space toggles the selected row

- **WHEN** a row is selected in the Changes or Files list and the user presses Space
- **THEN** that file's timeline toggles open or closed

#### Scenario: No timeline to unfold

- **WHEN** a file has no recorded version
- **THEN** its marker is not an active disclosure control

### Requirement: The timeline needs no per-file fetch and stays current

The viewer SHALL derive a file's timeline from the changes feed it already holds for every screen, so the all-files index SHALL carry no per-file change history and the viewer SHALL make no per-file history request. While a timeline is unfolded, the viewer SHALL update it when that file changes, without the user reloading the page.

#### Scenario: The index stays free of per-file history

- **WHEN** the Files screen is loaded
- **THEN** the index payload carries each file's latest description only, not its version history

#### Scenario: An unfolded timeline stays current

- **WHEN** a file gains a version while its timeline is unfolded
- **THEN** the panel gains the new entry within a few seconds without user action

### Requirement: Reader shows the file's description

The Reader SHALL show the shown file's description under its path, in full, when
the file has one.

#### Scenario: Reader header carries the description

- **WHEN** the Reader opens a file whose latest version carries a description
- **THEN** the description is shown under the path in the Reader's header

#### Scenario: A long description is readable in full

- **WHEN** the file's description is longer than the bar is wide
- **THEN** the whole description is readable under the path, wrapping rather than
  ending in an ellipsis

### Requirement: Descriptions keep the viewer read-only

Showing a description and unfolding its history SHALL NOT create, change, or delete any memory file or version record, and SHALL NOT widen the viewer's Content-Security-Policy.

#### Scenario: No memory is changed

- **WHEN** the user views a description or unfolds its history
- **THEN** no memory file or version record is created, changed, or deleted

#### Scenario: The policy stays as it was

- **WHEN** the page that offers the description controls is requested
- **THEN** its Content-Security-Policy is unchanged from the rest of the viewer

### Requirement: Viewer declares a tab icon

Every screen's document SHALL declare a tab icon served from the viewer's own
origin, so the browser tab shows a memorija mark rather than a blank page glyph.
The declaration SHALL appear on every screen address the viewer serves,
including the not-found screen, and SHALL reference no origin other than the
viewer's own.

#### Scenario: The shell declares an icon

- **WHEN** any screen address is requested
- **THEN** the served document declares a tab icon whose address is on the
  viewer's own origin

#### Scenario: The icon comes from the viewer's origin

- **WHEN** the browser requests the declared icon
- **THEN** the viewer serves the icon bytes with an image content type, and the
  page requests nothing from another host

#### Scenario: The icon needs no network access

- **WHEN** the machine has no network access and a screen is opened
- **THEN** the tab icon is served and shown as usual

#### Scenario: A browser without SVG icon support still shows a mark

- **WHEN** the browser does not render an SVG favicon
- **THEN** the viewer offers a raster icon it can render instead, so the tab
  still carries a mark

### Requirement: The default icon address returns the icon

A request for the browser's default icon address (`/favicon.ico`) SHALL return
the icon as an image, never the viewer's HTML shell.

#### Scenario: Default icon probe

- **WHEN** a browser requests `/favicon.ico` on its own, without reading the
  shell's declaration
- **THEN** the response is the icon with an image content type, not the viewer's
  HTML document

### Requirement: The tab icon keeps the script policy strict

Serving the tab icon SHALL NOT widen the viewer's script policy: the
Content-Security-Policy SHALL permit images from the viewer's own origin only,
SHALL keep script to the viewer's own origin, and SHALL continue to forbid inline
script, inline event handlers, and any third-party source.

#### Scenario: The policy permits same-origin images only

- **WHEN** any screen address is requested
- **THEN** its policy allows images from the viewer's own origin and no other
  source, while script stays same-origin and inline-free

### Requirement: The tab icon keeps the viewer read-only

Requesting the tab icon SHALL NOT create, change, or delete any memory file or
version record.

#### Scenario: No memory is changed

- **WHEN** the browser requests the tab icon
- **THEN** no memory file or version record is created, changed, or deleted

### Requirement: A long version history stays reachable

The Reader's version navigation SHALL keep a file's first recorded versions, its
latest versions, and the version on screen visible, and SHALL offer every
recorded version — including those it does not show as a chip — through a control
in the bar. Reaching a version SHALL NOT require horizontal scrolling.

#### Scenario: The ends and the shown version stay visible

- **WHEN** a file has more recorded versions than the bar can show
- **THEN** its first versions, its latest versions, and the version on screen are
  shown as chips

#### Scenario: The collapsed versions are reachable

- **WHEN** the user opens the version control
- **THEN** every recorded version is offered, and choosing one shows it in the
  Reader

#### Scenario: A shown version in the collapsed range is pulled out

- **WHEN** the Reader shows a recorded version that the elision would hide
- **THEN** that version is shown as a chip and marked as the version on screen

#### Scenario: A short history is shown whole

- **WHEN** every recorded version fits in the bar
- **THEN** they are all shown as chips and no collapse control is offered

#### Scenario: No sideways scrolling

- **WHEN** a file has a long recorded history
- **THEN** the visible chips and the collapse control fit the bar's width without
  horizontal scrolling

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

### Requirement: Times read relative to now

Every timestamp the viewer shows SHALL read as a label relative to the present
instead of an absolute date: `just now` under a minute; whole minutes under an
hour (`8m ago`); whole hours under a day (`3h ago`); whole days under a week
(`2d ago`); whole weeks under about a month (`3w ago`); whole months under a
year (`5mo ago`); whole years beyond (`2y ago`). Each label SHALL carry the
exact recorded time as a tooltip.

#### Scenario: Recent change reads in minutes

- **WHEN** a file's last change was recorded eight minutes before the page is
  shown
- **THEN** its time reads `8m ago`

#### Scenario: A change under a minute reads as just now

- **WHEN** a change was recorded less than a minute before the page is shown
- **THEN** its time reads `just now`

#### Scenario: Older ages step up the ladder

- **WHEN** a change was recorded three hours ago, then two days ago, then three
  weeks ago, then five months ago, then two years ago
- **THEN** its time reads `3h ago`, then `2d ago`, then `3w ago`, then `5mo ago`,
  then `2y ago`

#### Scenario: Ages are floored, not rounded up

- **WHEN** a change was recorded fifty-nine minutes ago
- **THEN** its time still reads `59m ago` rather than `1h ago`

#### Scenario: Every screen uses the relative label

- **WHEN** the Changes screen lists a file, the Files screen lists it, and its
  timeline is unfolded
- **THEN** the Changes row's time, the Files stamp, and each timeline row's time
  all read as relative labels

#### Scenario: The exact time stays reachable

- **WHEN** the user points at a relative label
- **THEN** a tooltip shows the exact recorded time

### Requirement: Relative time labels advance with the clock

While a screen is open, the viewer SHALL refresh its relative-time labels as
time passes, so a label moves to its next value (for example `4m ago` to
`5m ago`) without a new recorded change, a page reload, or user action, and
without disturbing scroll position, row focus, or an unfolded timeline.

#### Scenario: A label advances with no new change

- **WHEN** a screen stays open with no newly recorded change
- **THEN** its relative-time labels advance as the clock moves, without a reload

#### Scenario: A label crosses a threshold on its own

- **WHEN** a label's age crosses a ladder boundary, such as fifty-nine minutes to
  sixty
- **THEN** the label changes to the next value without a reload or user action

#### Scenario: Refreshing leaves the list undisturbed

- **WHEN** the labels refresh on the timer
- **THEN** the scroll position, the focused row, and any unfolded timeline are
  unchanged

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
