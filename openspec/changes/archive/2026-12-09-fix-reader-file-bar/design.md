# Design

## Context

See `proposal.md` — Why. The Reader's bar is built by `renderFileBar` in
`src/web/app.js` (about lines 1850–1915) and styled by `.file-bar` and
`.versions` in `src/web/app.css` (about lines 750–797). Today it is one flex row:
`.file-bar .name` on the left (the `:: path` line and, under it, the description
with `overflow: hidden; text-overflow: ellipsis; white-space: nowrap`) and
`.versions` on the right — `max-width: 65%; overflow-x: auto` — with every
recorded version as a chip. On render the strip sets `scrollLeft` to centre the
selected chip, so a long history shows its tail and hides the rest with no
affordance. The 40rem media query already stacks `.versions` under the name.

Data the bar already has, so nothing new is needed from the server: `data.history`
(one entry per recorded version, oldest first, with `seq`, `recorded_at`, `cause`,
`added`, `removed`), `data.version`, `data.is_current`, `data.latest_version`, and
`data.description`.

Constraints that shape the approach:

- Versions stay real links to the Reader addresses, so a version remains
  bookmarkable, copyable and middle-clickable (spec: `web-ui`, "Each file has a
  stable URL"; design D6 of `restyle-web-terminal-idiom`).
- No front-end build step and no new dependency (README, Development).
- The archive records that `restyle-web-terminal-idiom`'s "horizontally
  scrollable strip … no elision logic" and `separate-web-ui-views`' "a file with
  40 versions gets a scrolling strip" are superseded for long histories.

## Goals / Non-Goals

**Goals:**

- A long history shows its ends and the version on screen, with every version
  reachable and no sideways scrolling.
- The shown description is readable in full.
- The elision is computed in the client from `data.history`; no API, store, or
  CLI change.

**Non-Goals:**

- The Changes and Files screens' unfolded timelines, which are separate lists and
  already paginate by disclosure.
- The path's single-line ellipsis — a long path may still ellipsise.
- A separate "all versions" screen, pagination, or virtualisation.
- Any change to the version store or the `/api/file` payload.

## Decisions

**D1 — The bar becomes two stacked rows.** `.file-bar` turns into a column: the
identity block (the `:: path` line, then the description) and, beneath it, the
version row. The version row therefore has the bar's whole width instead of
competing with the description for 65% of it, and the description has the whole
width to wrap into. The 40rem media query's `.file-bar { flex-wrap: wrap }` and
`.versions` overrides become the normal layout and can go. *Alternative
considered:* keep the row and let only the description wrap — rejected, the two
would still fight for width and the strip would still be squeezed to 65%.

**D2 — Keep the ends, the shown version, and HEAD; collapse the middle.** From
`data.history` (oldest first) the visible set is: the first two recorded versions,
the last three, the version on screen when it is a recorded version not already
in that set, and HEAD. Everything else collapses into one control placed where
the gap falls (between the head chips and the tail chips). When at least two
versions would be hidden, the control is rendered; when fewer would be — a
history of a handful of versions — every chip is shown and no control appears, so
a short history looks exactly as it does today and a lone chip is never hidden
behind a control for nothing (the same spirit as `group-changes-by-file`'s "two
or more versions so a lone row never repeats the collapsed one").

The counts are a design choice, not a spec: the requirement is only that the ends
and the shown version stay visible and that every version is reachable. Two and
three keep the bar narrow while always showing both ends of the history.

**D3 — The control is a native `<details>` whose panel lists every version as a
link.** The `<summary>` is styled as a chip and reads the file's total version
count with a disclosure marker (e.g. `87 versions ▾`), matching the approved
mock; the panel lists every recorded version (oldest first) plus HEAD as the same
anchors the strip uses. Rationale: the collapsed versions keep their link
semantics, the disclosure needs no JavaScript state and is keyboard-operable and
screen-reader-announced by the platform, and it keeps the terminal idiom.
*Alternative considered:* a native `<select>` that navigates on change — rejected,
it is not a link (no middle-click, no copy-address, no open-in-new-tab) and its
native look fights the square-edged monospace bar.

**D4 — The open panel is a bounded block under the chip row.** `.versions` already
carries `position: relative`; the open panel is absolutely positioned at
`top: 100%`, spanning the bar's width, with a `max-height` and its own scroll so
an 87-entry list never grows the bar or pushes the file content down. *Alternative
considered:* an in-flow panel — rejected, it would reflow the file content every
time the control is opened.

**D5 — The description wraps in full.** `.file-bar .name .desc` loses
`overflow: hidden; text-overflow: ellipsis; white-space: nowrap` and keeps its
muted colour and size, so the whole description is readable; `.file-bar .name`
keeps `min-width: 0` so the *path* still ellipsises on one line rather than
forcing the bar wide. *Alternative considered:* keep one line and expose the full
text only in a `title` tooltip — rejected in review, the description should be
readable without hovering.

**D6 — The strip stops scrolling.** `.versions` loses `max-width: 65%` and
`overflow-x: auto` and gains `flex-wrap: wrap`, so a narrow bar wraps its chips
instead of hiding them; the `scrollLeft` centring in `renderFileBar` is removed
with the scroller. The selected marking is unchanged: the shown version's chip
carries `chip selected` and `aria-current="true"`, and HEAD carries them when the
current content is shown; because D2 always pulls the shown version into the
visible set, the mark is never hidden.

## Risks / Trade-offs

- [The elision hides a version a reader wanted at a glance] → The first versions,
  the latest versions, the version on screen and HEAD are always visible, and the
  control lists every version; a short history is never elided.
- [An 87-entry panel is a long list] → Bounded height with its own scroll, and the
  panel overlays the content rather than reflowing it (D4).
- [The open panel can overlap the first lines of the file] → Accepted; it is a
  transient popover closed by the summary or by navigating, and it keeps the bar
  and the content from moving.
- [Dropping the strip's auto-scroll changes behaviour an archived design chose] →
  Deliberate: the change records that `restyle-web-terminal-idiom`'s scrolling
  strip is superseded for long histories, and the elision keeps the ends visible
  so no scrolling is needed.
- [Wrapping the description makes the bar taller for a long description] →
  Accepted; the bar is the identity of the shown file and a wrapped line or two is
  the point of the change.

## Migration Plan

None. The change is client-side and read-only: no store, API, or memory-file
migration, and rollback is reverting the commit. On archive, note the version
navigation in the `README.md` web-viewer section and bump the crate version
(minor — a viewer behaviour change).

## Open Questions

None.
