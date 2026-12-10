# Design

## Context

See `proposal.md` for motivation. The viewer is a buildless single-page app:
`src/web/app.js` is embedded in the binary and renders every screen by hand, and
the server pushes the whole change feed and file index over Server-Sent Events
(`app.js:2057`). Three places render a timestamp today, all by slicing the stored
UTC ISO string:

| Place | Code | Today |
| --- | --- | --- |
| Changes row `.when` | `app.js:1277` | `recorded_at.slice(11, 19)` -> `14:23:05` |
| Files stamp `.stamp` | `app.js:1604` | `slice(0,10) + " " + slice(11,16)` -> `2026-12-09 14:23` |
| Timeline row `.t` | `app.js:1329` | `slice(0,10) + " " + slice(11,16)` -> `2026-12-09 14:23` |

There is no clock in the page: `app.js` has no `setInterval`, and the only update
path is the SSE push, which fires on a recorded change rather than on time. The
three columns are fixed-width and `white-space: nowrap`: the Changes row's first
track is `5.2rem`, the Files stamp `min-width: 16ch`, the timeline time `11rem`.

## Goals / Non-Goals

**Goals:**

- One relative-time rule shared by all three places, computed on the client so it
  reflects the reader's own clock.
- Labels that advance on their own while a screen is open, without disturbing
  what the reader is looking at.
- The exact recorded time remains reachable.

**Non-Goals:**

- Changing what the server sends or how it stores time; the wire format stays
  `recorded_at` as a UTC ISO string.
- Any new timestamp in the Reader, which shows none today.
- Touching the version-chip tooltips (`versionTitle`, `app.js:1982`), which show
  message, cause and size and are not the row's time.

## Decisions

### D1: One pure helper computes the label

Add `relativeTime(iso, now)` returning the compact label, and keep it pure so the
ladder is one readable block. `now` is injected (defaults to `Date.now()`) purely
so a future test can pin it; nothing else needs it.

Ladder, with ages floored rather than rounded up so a label never claims more time
than has passed:

| Age | Label |
| --- | --- |
| < 60 s | `just now` |
| < 60 min | `<n>m ago` |
| < 24 h | `<n>h ago` |
| < 7 d | `<n>d ago` |
| < ~4 weeks | `<n>w ago` |
| < 12 months | `<n>mo ago` |
| otherwise | `<n>y ago` |

Alternatives considered: `Intl.RelativeTimeFormat` was rejected because it renders
verbose, locale-shaped text (`5 minutes ago`) that does not fit the fixed columns
and has no `just now`; a server-side label was rejected because the label depends
on the reader's clock, not the server's.

### D2: `just now` under a minute keeps the tick cheap

Showing `42s ago` would force a one-second timer for every open page. `just now`
below a minute means the finest label step is one minute, so a coarse timer
suffices.

### D3: Carry the exact time on the node, and rewrite in place

Each of the three time nodes gets a `data-at` attribute holding its ISO string,
and a single shared updater walks the nodes and rewrites only `textContent` on a
timer. The alternative - re-running `renderChangesFeed` / `renderFilesList` on
every tick - rebuilds every row, re-runs the timespan filter, and can move the
reader's scroll or focus for no reason. In-place rewriting leaves scroll position,
row focus, and an unfolded timeline untouched, which is what the spec asks for.

`data-at` must be set at each of the three construction sites (`changeGroup`,
`fileEntry`, `renderTimeline`); rows rebuilt by an SSE push carry it again
because they are rebuilt through the same functions.

### D4: The tooltip shows the exact time in local time

`title` on each label carries the exact recorded time, formatted in the reader's
local zone (`new Date(iso).toLocaleString()`). This also quietly corrects the
current UTC display for anyone hovering a label. A missing or unparsable value
falls back to the raw string so nothing disappears.

### D5: Tick interval of about 30 seconds

Minute-granularity labels make a 30-second tick plenty: a label is at most half a
minute stale, and the cost is one short DOM walk. A minute-aligned tick is a
reasonable variant; the exact cadence is an implementation detail, not a spec
one.

### D6: Future or skewed timestamps clamp to `just now`

A file whose filesystem stamp is ahead of the client clock (skew, or a file
touched with a future time) must not read `in -3m`. Any negative age renders as
`just now`.

### D7: No CSS change

The longest compact label (`11mo ago`) fits the existing `5.2rem`, `16ch` and
`11rem` tracks, so no column moves. This holds only for the compact style; a
verbose style would need the Changes and Files columns widened.

## Risks / Trade-offs

- **Relative labels lose the exact date at a glance, most visibly in the
  timeline, a history view** -> the tooltip carries the exact time, and the
  timeline keeps every row's own version and message as context.
- **An in-place tick does not re-apply the timespan filter**, so a row that ages
  past the 24-hour window stays until the next SSE push re-filters it -> accepted;
  the next recorded change clears it within seconds, and re-filtering on every
  tick would risk yanking rows out from under a reader.
- **Three construction sites must all set `data-at`** -> a row that forgets it
  simply keeps its initial label (it still renders correctly once), so the
  failure is cosmetic and easy to spot; the sites are the same three the table
  above names.
- **The viewer's JavaScript has no test harness** - the Rust tests cover the HTTP
  API and posture, not the DOM -> keep the helper pure and verify the labels in a
  browser; the change adds no server behavior for the existing tests to cover.

## Migration Plan

None: the change is view-only, stores nothing new, and is reverted by reverting
the `app.js` edit.

## Open Questions

- Whether the Files stamp, which has spare column width, should also keep a
  visible absolute time beside its label. Deferrable; it does not change the
  requirements or the approach.
