# Design

## Context

See `proposal.md` — Why. The viewer's assets are embedded in the binary and
served from `src/web/mod.rs`: one shell (`INDEX_HTML`), a stylesheet, two client
scripts and the vendored Mermaid bundle, each its own route with a fixed
content type and `Cache-Control: no-cache`. `index.html`'s `<head>` carries the
title, viewport, stylesheet and `prefs.js` — and no icon declaration, so the
browser falls back to its blank-page glyph.

Two facts shape the approach:

- The shell's `CSP` is `default-src 'none'; script-src 'self'; style-src 'self'
  'unsafe-inline'; connect-src 'self'; base-uri 'none'; form-action 'none'`.
  A browser governs its favicon fetch with `img-src` (MDN lists favicons under
  `img-src`), so `default-src 'none'` blocks any icon the shell declares.
- Safari renders an SVG favicon only from Safari 26 on; earlier Safari needs a
  raster icon. Chromium, Firefox and Edge render SVG today.

Also worth fixing while here: `/favicon.ico` is not a route, so today it falls
through to `fallback` and answers the browser's default icon probe with the
HTML shell.

## Goals / Non-Goals

**Goals:**

- A tab icon on every screen, served from the viewer's own origin, with no
  front-end build step and no new dependency.
- The smallest Content-Security-Policy change an icon needs, and no change to
  the script policy.
- The browser's default icon probe answered with an image, not HTML.

**Non-Goals:**

- The macOS app bundle's icon (`dist/Memorija.app`), a repository/social
  preview image, or the GitHub release assets — the request is the browser tab.
- The in-page branding (the header's `~/memorija` wordmark) — unchanged.
- A per-appearance icon variant; one artwork covers both browser chromes (D4).
- Any icon control in the settings dialog; the icon is not user-configurable.

## Decisions

**D1 — An SVG favicon embedded like the other assets.** `src/web/favicon.svg` is
added and embedded with `include_str!`, served at `/favicon.svg` as
`image/svg+xml` with `Cache-Control: no-cache`, and declared in `index.html` as
`<link rel="icon" type="image/svg+xml" sizes="any" href="/favicon.svg">`. This
keeps the "no front-end build step" property (README, Development) and matches
how every other asset is delivered.

The artwork is the `~/` mark the user chose from the preview, drawn to be legible
at 16px, on the viewer's own accent with a square edge (`--radius: 0`):

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">
  <rect width="32" height="32" fill="#0b62d6"/>
  <path d="M4 17C6.5 12.5 9.5 12.5 11.5 15.5C13.5 18.5 16.5 18.5 19 14"
        fill="none" stroke="#fff" stroke-width="2.7" stroke-linecap="round"/>
  <path d="M21.5 25 27 7" fill="none" stroke="#fff" stroke-width="2.9"
        stroke-linecap="round"/>
</svg>
```

The paths are stroke-only, so the icon does not depend on a font being present —
important because a favicon's SVG is rendered without the page's font stack.

**D2 — The Content-Security-Policy gains exactly `img-src 'self'`.** Without it
the declared icon is blocked (Context). The directive is placed after
`style-src`, giving
`default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline';
img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'`.
`script-src` stays `'self'` and inline-free; no `data:` and no third-party source
is allowed, so an image can come from the viewer only. The `CSP` doc comment in
`src/web/mod.rs` records this as the second documented relaxation beside
`style-src`'s, with the reason.

*Alternatives considered:* inlining the icon as a `data:` URI in the `<link>` —
rejected, because it still needs `img-src data:` and widens the policy for every
image rather than permitting the viewer's own asset; serving no icon and relying
on the title text — rejected, that is the problem being solved.

The existing test that asserts the exact CSP string must be updated with it.
The spec requirements that say a control "SHALL NOT widen the
Content-Security-Policy" (the copy control, descriptions) constrain those
controls, not the shell's policy, and stay satisfied.

**D3 — A PNG fallback for browsers without SVG favicon support.**
`src/web/favicon.png` (32×32) is embedded with `include_bytes!`, served at
`/favicon.png` as `image/png`, and declared after the SVG as
`<link rel="icon" type="image/png" sizes="32x32" href="/favicon.png">`. A
browser that cannot render SVG picks the PNG; the rest pick the SVG.

The PNG is a committed binary (a few hundred bytes), generated once from the SVG
with whatever renderer is at hand — `qlmanage -t -s 32 -o <dir> favicon.svg` on
macOS, or `rsvg-convert -w 32 -h 32 favicon.svg -o favicon.png`. The SVG stays
the source of truth; the regeneration command belongs in the task that produces
it and in the asset's neighbourhood, so a later artwork change re-derives the
PNG rather than hand-editing it.

*Alternative considered:* SVG only. Rejected — Safari before 26 is a real macOS
browser and would show no mark, which is the reported problem.

**D4 — One fixed palette, not a theme-adaptive icon.** The square is the
light-mode accent `#0b62d6` with a white mark. A solid, saturated square with a
contrasting glyph reads on both light and dark tab strips, so one artwork serves
both. *Alternative considered:* an SVG carrying `prefers-color-scheme` to switch
to the dark accent `#6aa8ff`. Rejected: the raster fallback cannot adapt, so the
two icons would drift, and the project already warns about keeping duplicated
palettes in step (app.css); the gain is cosmetic.

**D5 — `/favicon.ico` serves the PNG.** A route answers the browser's default
icon probe with the same PNG bytes and `image/png`, instead of letting it fall
through to the shell. Modern browsers accept a PNG at that address; an
`image/png` body is strictly better than the HTML document the path returns
today.

**D6 — The icon responses carry `Cache-Control: no-cache`,** like every other
asset, so a rebuilt binary is not shadowed by a favicon a browser cached from an
earlier run. Browsers cache favicons hard; `no-cache` is the best the server can
do, and a stale icon until the browser's own refresh is accepted (Risks).

**D7 — No new module or state.** The icon routes join the existing asset routes
in `app()`; the PNG needs a small bytes variant of `asset_response`
(`&'static [u8]` body) since the current helper takes `&'static str`.

## Risks / Trade-offs

- [The CSP relaxation is read as a security regression] → It permits images from
  the viewer's own origin only; `script-src` and `connect-src` are untouched, and
  the comment and spec requirement state the images-only scope.
- [A stale favicon after the artwork changes] → `Cache-Control: no-cache` on all
  three icon routes; a browser that keeps an old icon until its next restart is
  accepted.
- [The committed PNG drifts from the SVG] → The SVG is the source of truth and
  the regeneration command is recorded with the task; the PNG is small and has
  one obvious job.
- [Safari before 26 shows the raster icon only, with no adaptation] → Accepted;
  the raster icon uses the same fixed palette by design (D4).
- [Some very old browser expects a real ICO container at `/favicon.ico`] →
  Accepted; current browsers sniff the image type, and the declared
  `<link rel="icon">` icons are the primary path.

## Migration Plan

None. The change is additive and read-only: no store or memory-file migration,
and rollback is reverting the commit. On archive, note the tab icon in the
`README.md` web-viewer section and bump the crate version (minor — a new viewer
feature).

## Open Questions

None.
