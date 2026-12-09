// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pictures a Markdown body names, read the way the text view reads the body, and the
//! body with the refused ones written out as words.
//!
//! The scan only decides what to ask the host for and what to write as words; it is not what
//! keeps a body from fetching. The text view resolves every picture it draws through the
//! pane, which only ever hands it bytes the host gave, so a picture the scan does not follow
//! (an `<img>` inside `<svg>` or `<math>` markup, say) fails to load and is never fetched.

use std::{collections::HashMap, ops::Range};

use markdown::{ParseOptions, mdast::Node};

/// A picture named in a Markdown body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Picture {
    /// The bytes of the source it is written in.
    pub span: Range<usize>,
    /// The name it gives the picture (its URL in Markdown terms), character references
    /// decoded.
    pub name: String,
    /// What to draw in its place when it is refused.
    pub alt: String,
    /// Written as an HTML tag rather than in Markdown.
    pub html: bool,
    /// Inside a block of raw HTML, where the words that replace it are HTML too; otherwise
    /// they are Markdown, even for an inline `<img>` tag.
    pub raw: bool,
}

/// The pictures in a Markdown body, in source order. The body is read with the grammar and
/// the options the text view draws it with: math on, and the text between two dollar signs
/// that no math renderer claims read again as prose, as the view does.
pub(crate) fn pictures(src: &str) -> Vec<Picture> {
    let mut options = ParseOptions::gfm();
    options.constructs.math_text = true;
    options.constructs.math_flow = true;
    let Ok(root) = markdown::to_mdast(src, &options) else {
        return Vec::new();
    };
    let mut defs = HashMap::new();
    definitions(&root, &mut defs);
    let mut out = Vec::new();
    walk(src, &root, 0, false, &defs, &mut out);
    out.sort_by_key(|p| p.span.start);
    out
}

fn definitions(node: &Node, defs: &mut HashMap<String, String>) {
    if let Node::Definition(d) = node {
        defs.entry(d.identifier.clone())
            .or_insert_with(|| d.url.clone());
    }
    for child in node.children().into_iter().flatten() {
        definitions(child, defs);
    }
}

/// Visit `node`, whose positions are counted from byte `at` of `src`; `inline` when it is
/// inside a paragraph, a heading or a table cell rather than between blocks.
fn walk(
    src: &str,
    node: &Node,
    at: usize,
    inline: bool,
    defs: &HashMap<String, String>,
    out: &mut Vec<Picture>,
) {
    let span = node
        .position()
        .map(|p| at + p.start.offset..at + p.end.offset)
        .filter(|r| r.start <= r.end && src.get(r.clone()).is_some());
    match (node, span) {
        (Node::Image(i), Some(span)) => out.push(Picture {
            span,
            name: i.url.clone(),
            alt: i.alt.clone(),
            html: false,
            raw: false,
        }),
        (Node::ImageReference(r), Some(span)) => {
            if let Some(name) = defs.get(&r.identifier) {
                out.push(Picture {
                    span,
                    name: name.clone(),
                    alt: r.alt.clone(),
                    html: false,
                    raw: false,
                });
            }
        }
        (Node::Html(_), Some(span)) => {
            out.extend(html_pictures(&src[span.clone()], span.start, !inline));
        }
        (Node::InlineMath(_), Some(span)) => {
            for child in prose(&src[span.clone()]) {
                walk(src, &child, span.start, true, defs, out);
            }
        }
        _ => {}
    }
    let flow = matches!(
        node,
        Node::Root(_)
            | Node::Blockquote(_)
            | Node::List(_)
            | Node::ListItem(_)
            | Node::FootnoteDefinition(_)
    );
    for child in node.children().into_iter().flatten() {
        walk(src, child, at, !flow, defs, out);
    }
}

/// The text between two dollar signs read again as prose, as the text view reads math no
/// renderer claims: the nodes of its one paragraph, counted from the first dollar sign.
/// Nothing when it holds no markup.
fn prose(literal: &str) -> Vec<Node> {
    let markup = literal.bytes().any(|b| b"<*_[`~\\!&".contains(&b))
        || literal.contains("://")
        || literal.contains("www.");
    if !markup {
        return Vec::new();
    }
    let options = ParseOptions::gfm();
    let Ok(Node::Root(root)) = markdown::to_mdast(literal, &options) else {
        return Vec::new();
    };
    match <[Node; 1]>::try_from(root.children) {
        Ok([Node::Paragraph(p)]) => p.children,
        _ => Vec::new(),
    }
}

/// Elements whose content HTML reads as text, so a tag inside them is not one.
const RAW_TEXT: [&str; 9] = [
    "script", "style", "textarea", "title", "xmp", "iframe", "noembed", "noframes", "noscript",
];

/// The `<img>` tags (and `<image>`, which HTML reads as one) in raw HTML that starts at byte
/// `at` of the body. Comments, declarations, the content of `<script>`, `<textarea>` and the
/// like, and text inside other tags hold no picture. A tag with no `src` draws nothing and
/// a tag that is never closed is dropped, as HTML does.
fn html_pictures(html: &str, at: usize, raw: bool) -> Vec<Picture> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(lt) = html[i..].find('<').map(|o| o + i) {
        let rest = &html[lt + 1..];
        if let Some(body) = rest.strip_prefix("!--") {
            let body_at = lt + 4;
            i = if body.starts_with('>') {
                body_at + 1
            } else if body.starts_with("->") {
                body_at + 2
            } else {
                body.find("-->").map_or(html.len(), |e| body_at + e + 3)
            };
            continue;
        }
        let close = rest.starts_with('/');
        let name_at = lt + 1 + usize::from(close);
        if !html[name_at..].starts_with(|c: char| c.is_ascii_alphabetic()) {
            // `<!…>`, `<?…>` and `</…>` that is no end tag run to the next `>`; a lone `<`
            // is text.
            i = if rest.starts_with(['!', '?']) || close {
                rest.find('>').map_or(html.len(), |e| lt + 1 + e + 1)
            } else {
                lt + 1
            };
            continue;
        }
        let name_end = html[name_at..]
            .find(|c: char| c.is_ascii_whitespace() || c == '/' || c == '>')
            .map_or(html.len(), |e| name_at + e);
        let name = html[name_at..name_end].to_ascii_lowercase();
        let (attrs, end) = attributes(html, name_end);
        let Some(end) = end else {
            break;
        };
        i = end;
        if close {
            continue;
        }
        let get = |k: &str| attrs.iter().find(|(n, _)| n == k).map(|(_, v)| decode(v));
        if name == "img" || name == "image" {
            if let Some(src) = get("src") {
                out.push(Picture {
                    span: at + lt..at + end,
                    name: src,
                    alt: get("alt").unwrap_or_default(),
                    html: true,
                    raw,
                });
            }
        } else if name == "plaintext" {
            break;
        } else if RAW_TEXT.contains(&name.as_str()) {
            i = closing(html, end, &name);
        }
    }
    out
}

/// Where the end tag `</name` of a text-only element starts, from byte `from`; the end of
/// the text when there is none.
fn closing(html: &str, from: usize, name: &str) -> usize {
    let lower = html.to_ascii_lowercase();
    let want = format!("</{name}");
    let mut i = from;
    while let Some(o) = lower[i..].find(&want) {
        let after = i + o + want.len();
        if lower[after..]
            .chars()
            .next()
            .is_none_or(|c| c.is_ascii_whitespace() || c == '/' || c == '>')
        {
            return i + o;
        }
        i = after;
    }
    html.len()
}

/// The attributes of a tag whose name ends at byte `i`, by lowercased name with their
/// values as written, and the byte after the tag's `>` (None when it is not closed).
fn attributes(html: &str, mut i: usize) -> (Vec<(String, String)>, Option<usize>) {
    let b = html.as_bytes();
    let mut out = Vec::new();
    loop {
        while i < b.len() && (b[i].is_ascii_whitespace() || b[i] == b'/') {
            i += 1;
        }
        if i >= b.len() {
            return (out, None);
        }
        if b[i] == b'>' {
            return (out, Some(i + 1));
        }
        let start = i;
        i += 1;
        while i < b.len() && !b[i].is_ascii_whitespace() && !b"=>/".contains(&b[i]) {
            i += 1;
        }
        let name = html[start..i].to_ascii_lowercase();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && b[i].is_ascii_whitespace() {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                let s = i + 1;
                i = s;
                while i < b.len() && b[i] != q {
                    i += 1;
                }
                if i >= b.len() {
                    return (out, None);
                }
                value = html[s..i].to_string();
                i += 1;
            } else {
                let s = i;
                while i < b.len() && !b[i].is_ascii_whitespace() && b[i] != b'>' {
                    i += 1;
                }
                value = html[s..i].to_string();
            }
        }
        out.push((name, value));
    }
}

/// An attribute value with its character references decoded as HTML decodes them: numeric
/// ones with or without the `;`, named ones from HTML's table, and a name with no `;` only
/// where HTML still reads it in an attribute (not before `=` or a letter or digit).
fn decode(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut rest = v;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        match reference(after) {
            Some((text, used)) => {
                out.push_str(&text);
                rest = &after[used..];
            }
            None => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The text a character reference stands for and how many bytes after its `&` it takes.
fn reference(s: &str) -> Option<(String, usize)> {
    if let Some(num) = s.strip_prefix('#') {
        let (hex, digits) = match num.strip_prefix(['x', 'X']) {
            Some(h) => (true, h),
            None => (false, num),
        };
        let len = digits
            .find(|c: char| {
                !(if hex {
                    c.is_ascii_hexdigit()
                } else {
                    c.is_ascii_digit()
                })
            })
            .unwrap_or(digits.len());
        if len == 0 {
            return None;
        }
        let code = u32::from_str_radix(&digits[..len], if hex { 16 } else { 10 }).ok();
        let c = code
            .filter(|c| *c != 0)
            .and_then(char::from_u32)
            .unwrap_or('\u{fffd}');
        let semi = usize::from(digits[len..].starts_with(';'));
        return Some((c.to_string(), 1 + usize::from(hex) + len + semi));
    }
    let run = s
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(s.len())
        .min(32);
    if s[run..].starts_with(';')
        && let Some(text) = named(&s[..=run])
    {
        return Some((text, run + 1));
    }
    // A name HTML also knows without its `;`: the longest such, unless a letter, a digit or
    // `=` follows it.
    (2..=run).rev().find_map(|n| {
        let text = named(&s[..n])?;
        let next = s[n..].chars().next();
        (!next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '=')).then_some((text, n))
    })
}

fn named(name: &str) -> Option<String> {
    let &(first, second) = html5ever::data::NAMED_ENTITIES.get(name)?;
    let mut out = String::new();
    out.push(char::from_u32(first).filter(|c| *c != '\0')?);
    if second != 0 {
        out.push(char::from_u32(second)?);
    }
    Some(out)
}

/// What separates the words of a refused picture from text they would join up with (or that
/// would join up across them) into a link, a picture, a tag or a bare web address. It draws
/// nothing. Words next to a space or a bracket, quote or comma they cannot join need none.
const SEPARATOR: &str = "<!---->";

/// The body with every picture that `keep` refuses written as its alt text, so the text view
/// draws words where the picture would be and has no image to load. The words are escaped
/// for where they land (Markdown, or the HTML of a raw HTML block), and are set apart from
/// any text they touch, so nothing new forms from them and their neighbours.
pub(crate) fn without_refused(src: &str, pics: &[Picture], keep: impl Fn(usize) -> bool) -> String {
    let mut out = String::with_capacity(src.len());
    let mut at = 0;
    for (i, p) in pics.iter().enumerate() {
        if keep(i) || p.span.start < at {
            continue;
        }
        out.push_str(&src[at..p.span.start]);
        let alt = p.alt.split_whitespace().collect::<Vec<_>>().join(" ");
        if p.raw {
            for c in alt.chars() {
                match c {
                    '<' => out.push_str("&lt;"),
                    '>' => out.push_str("&gt;"),
                    '&' => out.push_str("&amp;"),
                    '"' => out.push_str("&quot;"),
                    c => out.push(c),
                }
            }
        } else {
            let touches = |c: Option<char>, free: &str| {
                c.is_some_and(|c| !c.is_whitespace() && !free.contains(c))
            };
            let before = touches(out.chars().next_back(), "[()*~\"',;?|");
            // A mark that ends a sentence touches nothing when a space or the end follows.
            let mut next = src[p.span.end..].chars();
            let after = match (next.next(), next.next()) {
                (Some(c), n) if ".,:;!?".contains(c) => !n.is_none_or(char::is_whitespace),
                (c, _) => touches(c, "])*~\"'|"),
            };
            if before || (alt.is_empty() && after) {
                out.push_str(SEPARATOR);
            }
            for c in alt.chars() {
                if c.is_ascii_punctuation() {
                    out.push('\\');
                }
                out.push(c);
            }
            if after && !alt.is_empty() {
                out.push_str(SEPARATOR);
            }
        }
        at = p.span.end;
    }
    out.push_str(&src[at..]);
    out
}

#[cfg(test)]
#[path = "scan_tests.rs"]
mod tests;
