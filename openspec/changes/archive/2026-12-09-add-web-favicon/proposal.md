# Proposal

## Why

The viewer is served at a local address with no tab icon, so every `memorija web`
tab looks like the same blank page glyph as any other unmarked tab. With a few
tabs open, finding the viewer means reading titles one by one. A tab icon gives
it a mark that is recognized at a glance.

## What Changes

- Add a tab icon to the viewer: every screen's document declares a favicon,
  served from the viewer's own origin like its other assets, so the browser tab
  shows a memorija mark instead of the blank page glyph.
- Use the viewer's own brand mark: the `~/` prompt from the header, white on the
  accent-blue square, in keeping with the square-edged terminal look.
- Serve both an SVG icon and a small raster (PNG) icon, so a browser that does
  not render SVG favicons (Safari before 26) still shows the mark.
- Allow images from the viewer's own origin in the Content-Security-Policy
  (`img-src 'self'`), the minimum a same-origin icon needs; script stays
  same-origin and inline-free and no third-party or `data:` source is allowed.
- Serve the browser's default `/favicon.ico` probe as an image rather than the
  HTML shell, which is what that path returns today.
- The viewer stays read-only: requesting the icon touches no memory file and no
  version record.

## Capabilities

### New Capabilities

None. The tab icon is a new behavior of the existing viewer.

### Modified Capabilities

- `web-ui`: the viewer gains a requirement to declare and serve a tab icon from
  its own origin (with a raster fallback and the default icon address handled),
  and its Content-Security-Policy requirement gains the images-from-own-origin
  allowance while script stays strict.

## Impact

- `src/web/favicon.svg` (new) — the icon artwork, the source of truth.
- `src/web/favicon.png` (new) — the 32×32 raster fallback, generated once from
  the SVG.
- `src/web/index.html` — the `<link rel="icon">` declarations in `<head>`.
- `src/web/mod.rs` — routes for `/favicon.svg`, `/favicon.png` and
  `/favicon.ico`; the SVG embedded with `include_str!`, the PNG with
  `include_bytes!`; the `CSP` constant gains `img-src 'self'`.
- `src/web/mod.rs` tests — the exact-CSP assertion is updated, plus coverage for
  the declared icon, the served icon bytes and content types, and the absence of
  any third-party source.
- `README.md` — the web-viewer section notes the tab icon.
