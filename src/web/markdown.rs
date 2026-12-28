//! Server-side markdown → HTML rendering for the web viewer (design D2).

use std::path::Path;

use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, html};

/// The bytes percent-encoded in a `path=` query value (design D6): everything
/// except the unreserved characters and `/`, so a filename containing `&`,
/// `#`, `?`, a space, or a non-ASCII character cannot break out of the value.
pub(super) const PATH_ENCODE: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'!')
    .add(b'"')
    .add(b'#')
    .add(b'$')
    .add(b'%')
    .add(b'&')
    .add(b'\'')
    .add(b'(')
    .add(b')')
    .add(b'*')
    .add(b'+')
    .add(b',')
    .add(b':')
    .add(b';')
    .add(b'<')
    .add(b'=')
    .add(b'>')
    .add(b'?')
    .add(b'@')
    .add(b'[')
    .add(b'\\')
    .add(b']')
    .add(b'^')
    .add(b'`')
    .add(b'{')
    .add(b'|')
    .add(b'}');

/// Render a memory file's markdown into HTML. Raw HTML in the source is
/// escaped instead of passed through (pulldown-cmark forwards HTML events
/// verbatim, so they are rewritten to text here, which `push_html` then
/// escapes): a `<script>` tag in a memory file renders as visible text and
/// cannot execute in the browser.
///
/// A link whose target resolves to an existing file under the memory root
/// becomes the viewer's own Reader address, so following it opens that file
/// (design D1, D2, D4). `rel` is the shown file's `/`-separated key and `from`
/// is the Reader origin (`files` or `changes`) a rewritten link carries. A link
/// that leaves the memory root is refused and rendered as its text (design D3);
/// every other link keeps the target written in the document.
pub fn render(source: &str, root: &Path, rel: &str, from: &str) -> String {
    let mut options = Options::empty();
    options
        .insert(Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS);
    let mut events: Vec<Event> = Vec::new();
    // A refused link is dropped while its text stays; markdown links cannot
    // nest, so one flag covers the pair of events (design D3).
    let mut refused = false;
    for event in Parser::new_ext(source, options) {
        match event {
            Event::Html(html) | Event::InlineHtml(html) => events.push(Event::Text(html)),
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) => match link_target(root, rel, from, &dest_url) {
                LinkAction::Keep => events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url,
                    title,
                    id,
                })),
                LinkAction::Rewrite(url) => events.push(Event::Start(Tag::Link {
                    link_type,
                    dest_url: url.into(),
                    title,
                    id,
                })),
                LinkAction::Refuse => refused = true,
            },
            Event::End(TagEnd::Link) => {
                if refused {
                    refused = false;
                } else {
                    events.push(Event::End(TagEnd::Link));
                }
            }
            other => events.push(other),
        }
    }
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    out
}

/// What to do with one link target (design D2).
enum LinkAction {
    /// Leave the target exactly as written.
    Keep,
    /// Replace the target with the in-app Reader address.
    Rewrite(String),
    /// Drop the anchor, keeping its text.
    Refuse,
}

/// Classify a link target against the memory root (design D2).
fn link_target(root: &Path, rel: &str, from: &str, target: &str) -> LinkAction {
    // A URL with a scheme, or a pure fragment, is not a memory path.
    if is_scheme_url(target) || target.starts_with('#') {
        return LinkAction::Keep;
    }
    // The viewer has no in-page anchors, so a fragment is split off: a link to
    // `beta.md#notes` opens `beta.md` at its top.
    let path = target.split('#').next().unwrap_or(target);
    if path.is_empty() {
        return LinkAction::Keep;
    }
    // A target beginning with `/` resolves against the memory root; otherwise
    // against the shown file's directory, falling back to the memory root when
    // no file exists at the directory-relative path. `paths::resolve` applies
    // the same safety rules as the rest of the tool, refusing `..` traversal
    // out of the root and symlinks that leave it.
    let key = if path.starts_with('/') {
        match resolve_file_key(root, path) {
            Ok(Some(key)) => key,
            Ok(None) => return LinkAction::Keep,
            Err(()) => return LinkAction::Refuse,
        }
    } else if let Some((dir, _)) = rel.rsplit_once('/') {
        let dir_input = format!("{dir}/{path}");
        match resolve_file_key(root, &dir_input) {
            Ok(Some(key)) => key,
            Ok(None) => match resolve_file_key(root, path) {
                Ok(Some(key)) => key,
                Ok(None) => return LinkAction::Keep,
                Err(()) => return LinkAction::Refuse,
            },
            Err(()) => return LinkAction::Refuse,
        }
    } else {
        match resolve_file_key(root, path) {
            Ok(Some(key)) => key,
            Ok(None) => return LinkAction::Keep,
            Err(()) => return LinkAction::Refuse,
        }
    };
    LinkAction::Rewrite(format!(
        "/file?path={}&from={}",
        utf8_percent_encode(&key, PATH_ENCODE),
        from
    ))
}

/// Resolve `input` against `root`, returning `Ok(Some(key))` for an existing
/// non-root file, `Ok(None)` for a missing path / directory / root, or
/// `Err(())` when `paths::resolve` refuses the path (escape or outside symlink).
fn resolve_file_key(root: &Path, input: &str) -> Result<Option<String>, ()> {
    let resolved = crate::paths::resolve(root, input).map_err(|_| ())?;
    if resolved.is_root || !resolved.path.is_file() {
        return Ok(None);
    }
    Ok(crate::ops::rel_key(root, &resolved).ok())
}

/// Whether a target is a URL with a scheme (`https:`, `mailto:`, `data:`, …)
/// rather than a memory path. A `/` before the `:` means it is a path.
fn is_scheme_url(target: &str) -> bool {
    let Some(colon) = target.find(':') else {
        return false;
    };
    if let Some(slash) = target.find('/')
        && slash < colon
    {
        return false;
    }
    let scheme = &target[..colon];
    let mut chars = scheme.chars();
    match chars.next() {
        Some(first) if first.is_ascii_alphabetic() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.')
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Render with a root that holds no files: a file with no links renders the
    /// same whether or not the root exists.
    fn html(source: &str) -> String {
        let root = crate::testutil::temp_dir("markdown-render");
        render(source, &root, "notes.md", "changes")
    }

    /// A memory root holding the given files, keyed by `/`-separated path.
    fn root_with(files: &[(&str, &str)]) -> std::path::PathBuf {
        let root = crate::testutil::temp_dir("markdown-links");
        for (path, content) in files {
            let full = root.join(path);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(&full, content).unwrap();
        }
        root
    }

    #[test]
    fn renders_headings_lists_code_and_emphasis() {
        let html = html("# Title\n\n- one\n- two\n\n`code` and **bold**\n");
        assert!(html.contains("<h1>Title</h1>"), "{html}");
        assert!(html.contains("<ul>"), "{html}");
        assert!(html.contains("<li>one</li>"), "{html}");
        assert!(html.contains("<code>code</code>"), "{html}");
        assert!(html.contains("<strong>bold</strong>"), "{html}");
    }

    #[test]
    fn raw_html_is_escaped_to_text() {
        let html = html("before\n\n<script>alert(1)</script>\n\nafter\n");
        assert!(!html.contains("<script>"), "no live script tag: {html}");
        assert!(html.contains("&lt;script&gt;"), "escaped to text: {html}");
        assert!(
            html.contains("alert(1)"),
            "content still readable as text: {html}"
        );
    }

    #[test]
    fn inline_html_is_escaped_too() {
        let html = html("hello <img src=x onerror=alert(1)> world\n");
        assert!(!html.contains("<img"), "no live inline HTML: {html}");
        assert!(html.contains("&lt;img"), "escaped to text: {html}");
    }

    #[test]
    fn fenced_mermaid_blocks_keep_the_client_hook_and_escape_source() {
        let html = html("```mermaid\nflowchart LR\n  A[<script>alert(1)</script>] --> B\n```\n");
        assert!(
            html.contains(r#"<pre><code class="language-mermaid">"#),
            "the client finds diagrams by this class: {html}"
        );
        assert!(
            html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
            "diagram source is text, not markup: {html}"
        );
        assert!(!html.contains("<script"), "no live tag anywhere: {html}");
    }

    #[test]
    fn other_fences_keep_their_own_language_class() {
        let html = html("```rust\nfn main() {}\n```\n");
        assert!(
            html.contains(r#"<pre><code class="language-rust">"#),
            "{html}"
        );
        assert!(!html.contains("language-mermaid"), "{html}");
        assert!(html.contains("fn main() {}"), "{html}");
    }

    // --- document links (spec: Reader opens links between memory documents) ---

    #[test]
    fn a_relative_link_to_an_existing_memory_file_opens_the_reader() {
        let root = root_with(&[("projects/alpha.md", ""), ("projects/beta.md", "")]);
        let html = render(
            "See [beta](beta.md).\n",
            &root,
            "projects/alpha.md",
            "files",
        );
        assert!(
            html.contains(r#"href="/file?path=projects/beta.md&amp;from=files""#),
            "the sibling link is the Reader address: {html}"
        );
        assert!(html.contains(">beta</a>"), "the text is preserved: {html}");
    }

    #[test]
    fn a_parent_directory_link_that_stays_inside_the_root_is_rewritten() {
        let root = root_with(&[("projects/alpha.md", ""), ("MEMORY.md", "")]);
        let html = render(
            "Up [memory](../MEMORY.md).\n",
            &root,
            "projects/alpha.md",
            "changes",
        );
        assert!(
            html.contains(r#"href="/file?path=MEMORY.md&amp;from=changes""#),
            "{html}"
        );
    }

    #[test]
    fn a_root_relative_and_a_prefixed_link_both_resolve_against_the_root() {
        let root = root_with(&[("notes/ideas.md", "")]);
        let html = render(
            "[one](/notes/ideas.md) and [two](/memories/notes/ideas.md).\n",
            &root,
            "deep/here/notes.md",
            "changes",
        );
        let hits = html
            .matches(r#"href="/file?path=notes/ideas.md&amp;from=changes""#)
            .count();
        assert_eq!(hits, 2, "both spellings open the same file: {html}");
    }

    #[test]
    fn a_link_to_a_missing_file_directory_or_the_root_is_left_as_written() {
        let root = root_with(&[("projects/alpha.md", ""), ("adir/keep", "")]);
        let html = render(
            "[gone](missing.md) [dir](adir) [root](/)\n",
            &root,
            "projects/alpha.md",
            "changes",
        );
        assert!(html.contains(r#"href="missing.md""#), "{html}");
        assert!(html.contains(r#"href="adir""#), "{html}");
        assert!(html.contains(r#"href="/""#), "{html}");
        assert!(!html.contains("/file?"), "nothing was rewritten: {html}");
    }

    // --- links the viewer does not own (spec: external, fragment) ---

    #[test]
    fn external_and_fragment_links_keep_their_written_target() {
        let root = root_with(&[("notes.md", "")]);
        let html = render(
            "[web](https://example.com) [mail](mailto:a@b.c) [here](#section)\n",
            &root,
            "notes.md",
            "changes",
        );
        assert!(html.contains(r#"href="https://example.com""#), "{html}");
        assert!(html.contains(r#"href="mailto:a@b.c""#), "{html}");
        assert!(html.contains(r##"href="#section""##), "{html}");
        assert!(!html.contains("/file?"), "nothing was rewritten: {html}");
    }

    #[test]
    fn a_fragment_on_a_memory_link_opens_the_file_without_the_fragment() {
        let root = root_with(&[("projects/alpha.md", ""), ("projects/beta.md", "")]);
        let html = render(
            "[beta](beta.md#notes)\n",
            &root,
            "projects/alpha.md",
            "changes",
        );
        assert!(
            html.contains(r#"href="/file?path=projects/beta.md&amp;from=changes""#),
            "the file opens and the fragment is dropped: {html}"
        );
        assert!(
            !html.contains("#notes"),
            "no fragment reaches the href: {html}"
        );
    }

    // --- refused links (spec: a link that escapes the memory root is refused) ---

    #[test]
    fn a_traversal_link_is_rendered_as_plain_text() {
        let root = root_with(&[("projects/alpha.md", ""), ("projects/beta.md", "")]);
        let html = render(
            "[escape](../../secrets.txt) and [beta](beta.md)\n",
            &root,
            "projects/alpha.md",
            "changes",
        );
        assert!(
            !html.contains("secrets.txt\""),
            "no anchor for the escape: {html}"
        );
        assert!(html.contains("escape"), "the text stays readable: {html}");
        assert!(
            html.contains(r#"href="/file?path=projects/beta.md&amp;from=changes""#),
            "a neighbouring link still renders: {html}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_link_through_a_symlink_that_leaves_the_root_is_rendered_as_plain_text() {
        let outside = crate::testutil::temp_dir("markdown-outside");
        std::fs::write(outside.join("secret.md"), "top secret\n").unwrap();
        let root = root_with(&[("projects/alpha.md", "")]);
        std::os::unix::fs::symlink(outside.join("secret.md"), root.join("alias.md")).unwrap();

        let html = render(
            "[alias](../alias.md)\n",
            &root,
            "projects/alpha.md",
            "changes",
        );
        assert!(
            !html.contains("<a"),
            "no anchor for the escaping link: {html}"
        );
        assert!(html.contains("alias"), "the text stays readable: {html}");
    }

    // --- encoding (design D6) ---

    #[test]
    fn a_path_with_special_characters_yields_one_well_formed_href() {
        let root = root_with(&[("notes.md", ""), ("a b&c é.md", "")]);
        let html = render("[x](<a b&c é.md>)\n", &root, "notes.md", "changes");
        assert!(
            html.contains(r#"href="/file?path=a%20b%26c%20%C3%A9.md&amp;from=changes""#),
            "space, &, and a non-ASCII character are encoded: {html}"
        );
        assert_eq!(
            html.matches("/file?path=").count(),
            1,
            "a single, well-formed address: {html}"
        );
    }

    #[test]
    fn encode_path_encodes_a_hash_and_keeps_the_unreserved_characters() {
        let set = PATH_ENCODE;
        let encoded = utf8_percent_encode("a#b-c_d.e~f/g", set).to_string();
        assert_eq!(encoded, "a%23b-c_d.e~f/g");
    }

    #[test]
    fn unprefixed_store_relative_link_from_nested_file_falls_back_to_root() {
        let root = root_with(&[
            ("dreaming/last-run.md", ""),
            ("dreaming/findings/2026-12-17-proposal.md", ""),
        ]);
        let html = render(
            "[proposal](dreaming/findings/2026-12-17-proposal.md)\n",
            &root,
            "dreaming/last-run.md",
            "changes",
        );
        assert!(
            html.contains(
                r#"href="/file?path=dreaming/findings/2026-12-17-proposal.md&amp;from=changes""#
            ),
            "unprefixed store-relative link should fall back to root: {html}"
        );
    }

    #[test]
    fn directory_relative_link_takes_precedence_over_store_root_fallback() {
        let root = root_with(&[
            ("projects/alpha.md", ""),
            ("projects/notes/ideas.md", ""),
            ("notes/ideas.md", ""),
        ]);
        let html = render(
            "[ideas](notes/ideas.md)\n",
            &root,
            "projects/alpha.md",
            "files",
        );
        assert!(
            html.contains(r#"href="/file?path=projects/notes/ideas.md&amp;from=files""#),
            "directory-relative link must win when both exist: {html}"
        );
    }

    #[test]
    fn traversal_link_from_nested_file_is_refused_without_root_fallback() {
        let root = root_with(&[("projects/alpha.md", ""), ("secrets.txt", "")]);
        let html = render(
            "[escape](../../secrets.txt)\n",
            &root,
            "projects/alpha.md",
            "changes",
        );
        assert!(
            !html.contains("<a"),
            "must refuse traversal without fallback: {html}"
        );
        assert!(html.contains("escape"), "{html}");
    }
}
