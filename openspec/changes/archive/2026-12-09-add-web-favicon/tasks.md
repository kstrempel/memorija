# Tasks

## 1. Icon artwork and the raster fallback

- [x] 1.1 Add `src/web/favicon.svg` with the artwork from design D1 — the accent square and the stroke-only `~/` mark — and verify it is well-formed XML (`xmllint --noout src/web/favicon.svg`) and still legible at 16px when opened directly in a browser at that size.
- [x] 1.2 Generate `src/web/favicon.png` (32×32) from the SVG with the renderer at hand (`qlmanage -t -s 32 -o /tmp src/web/favicon.svg` or `rsvg-convert -w 32 -h 32 src/web/favicon.svg -o src/web/favicon.png`) and verify its pixel size and palette (`sips -g pixelWidth -g pixelHeight src/web/favicon.png` or `file`), so the fallback matches the SVG.

## 2. Serve the icons and relax the image policy

- [x] 2.1 In `src/web/mod.rs`, embed the two assets (`include_str!` for the SVG, `include_bytes!` for the PNG), add a bytes variant of `asset_response` taking `&'static [u8]`, and route `/favicon.svg` (`image/svg+xml`), `/favicon.png` (`image/png`) and `/favicon.ico` (the PNG bytes, `image/png`) with `Cache-Control: no-cache`; verify with a test in `src/web/mod.rs` that each path returns 200, the expected content type, a non-empty body, and `no-cache`, and that `/favicon.svg` and `/favicon.png` are not the HTML shell.
- [x] 2.2 Add `img-src 'self'` to the `CSP` constant (after `style-src`) and extend its doc comment with the reason, as the second documented relaxation beside `style-src`'s; verify by updating the exact-CSP assertion in `every_screen_address_serves_the_shell_with_a_tight_csp` to the new string and asserting `img-src` is `'self'` while `script-src` and `connect-src` stay `'self'` and `unsafe-eval` stays absent, then run `cargo test --lib`.

## 3. Declare the icon and document it

- [x] 3.1 In `src/web/index.html` add `<link rel="icon" type="image/svg+xml" sizes="any" href="/favicon.svg">` followed by `<link rel="icon" type="image/png" sizes="32x32" href="/favicon.png">` in `<head>`; verify by extending the shell test to assert both declarations are present on every screen address and that neither names a host other than the viewer's own, then run `cargo test`.
- [x] 3.2 Note the tab icon in the `README.md` web-viewer section (a sentence saying the viewer gives the browser tab a `~/` mark served from its own origin) and verify the sentence matches the shipped behavior.

## 4. Integration verification

- [x] 4.1 Run `cargo test` and `cargo build` clean, then start `cargo run -- web`, confirm the tab shows the mark in a light and a dark browser appearance, that `/favicon.ico` answers with an image, and that the browser's network panel shows no request to a third-party host; confirm that loading a screen and requesting the icons writes no memory file or version record.

## Workflow follow-up

- Archive the change after review, and bump the crate version in `Cargo.toml` (minor: a new viewer feature).
