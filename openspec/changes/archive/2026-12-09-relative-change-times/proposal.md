# Proposal

## Why

The viewer shows every timestamp as an absolute UTC string sliced from the stored
record. The Changes screen is the worst of the three: its row shows only a bare
`HH:MM:SS` with no date, so on the default 24-hour window a change from two days
ago reads as `14:23:05` and nothing tells you which day it was. Readers have to
compare that against the current clock by hand, and nothing on the page changes
as time passes — a row that reads `4m ago`-worth of freshness would sit frozen
until some other change arrived over the live stream.

## What Changes

- The Changes row, the Files stamp, and the timeline row show their time as a
  **relative label** instead of an absolute string: `just now`, then whole
  minutes (`8m ago`), hours (`3h ago`), days (`2d ago`), weeks (`3w ago`),
  months (`5mo ago`), and years (`2y ago`).
- Those labels **refresh on their own** while a screen is open, on a timer, so
  `4m ago` becomes `5m ago` as the clock advances, with no new change and no
  reload.
- The **exact recorded time stays reachable** as a tooltip on each label.
- The Changes row keeps its single-timestamp layout and the Files and timeline
  columns keep their current widths; the longest compact label fits.

## Capabilities

### New Capabilities

<!-- none -->

### Modified Capabilities

- `web-ui`: the Changes-row time, the Files-screen timestamp, and the timeline
  row time change from absolute strings to relative labels, and a new
  requirement makes those labels refresh with the clock while a screen is open.

## Impact

- `src/web/app.js`: a relative-time helper, the exact time carried on each time
  node, and one shared ticker that rewrites the labels in place.
- `openspec/specs/web-ui/spec.md`: the three time-display requirements and one
  new requirement, via this change's delta.
- No change to the server, the HTTP API, the CLI, the MCP tool, or the version
  store; no new asset and no expected CSS change.
