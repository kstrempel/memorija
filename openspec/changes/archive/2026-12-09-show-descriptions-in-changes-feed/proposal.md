# Proposal

## Why

The Files screen shows each file's description under its path, but the Changes
feed does not, so the one surface that shows what happened is also the one that
says least about *what the file is*. A reader scanning recent activity has to
open each file to learn its purpose. The descriptions already exist in the
version store and are already carried by the changes scan, so showing them in
the feed closes an inconsistency at almost no cost.

## What Changes

- The Changes feed shows, under each change's path, the file's current
  description when it has one, styled like the muted description line on the
  Files screen.
- The feed entry payload (`GET /api/changes`) gains the file's current
  description, taken from the same version scan that already supplies the feed
  and the Files index, so the two surfaces agree.
- A file with no description, and a `new` entry for a memory file the store has
  no record of (which by definition has no description), show no description
  line.
- The description is the file's **current** description — the same one the
  Files screen shows — not the description in effect at the change's version.
- No change to the memory tool, the version store, the CLI, or the viewer's
  read-only and sandbox guarantees.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `web-ui`: the Changes feed now shows each file's current description under
  its path, alongside the existing time, path, cause, and change size.

## Impact

- `src/web/mod.rs`: `FeedEntry` gains a `description` field, populated in
  `snapshot` from the description already gathered for the Files index.
- `src/web/app.js` and `src/web/app.css`: `changeRow` renders the description
  under the path, reusing the muted `.desc` treatment of the Files screen.
- Existing web-viewer tests that assert the feed payload shape are extended;
  no API is removed and no other surface changes.
