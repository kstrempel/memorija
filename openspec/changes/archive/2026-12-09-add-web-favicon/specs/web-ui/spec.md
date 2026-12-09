# Spec Delta

## ADDED Requirements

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
