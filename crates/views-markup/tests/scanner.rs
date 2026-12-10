// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Edges of the scanner: spans, attribute values, literal bodies, comments, tags left open,
//! and a stream that is fed one character at a time.

use views_markup::{
    AttrValue, Cut, Document, Element, MAX_DEPTH, Node, Span, Stream, line_col, parse,
};

fn el(n: &Node) -> &Element {
    match n {
        Node::Element(e) => e,
        other => panic!("expected element, got {other:?}"),
    }
}

fn text(n: &Node) -> &str {
    match n {
        Node::Text(t) => &t.text,
        other => panic!("expected text, got {other:?}"),
    }
}

fn codes(d: &Document) -> Vec<&'static str> {
    d.diagnostics.iter().map(|d| d.code).collect()
}

fn span_ok(src: &str, s: Span, what: &str) {
    assert!(
        s.start <= s.end && s.end <= src.len(),
        "{what}: {s:?} outside {src:?}"
    );
    assert!(
        src.is_char_boundary(s.start) && src.is_char_boundary(s.end),
        "{what}: {s:?} splits a character in {src:?}"
    );
}

/// What every tree must satisfy: spans inside the source on character boundaries, naming
/// their text, nested and in order; only the last node may be growing text.
fn check_nodes(src: &str, d: &Document, nodes: &[Node], within: Span, last_path: bool) {
    let mut at = within.start;
    for (k, n) in nodes.iter().enumerate() {
        let s = n.span();
        span_ok(src, s, "node");
        assert!(
            s.start >= at && s.end <= within.end,
            "{s:?} out of order or outside {within:?} in {src:?}"
        );
        at = s.end;
        let last = last_path && k + 1 == nodes.len();
        match n {
            Node::Element(e) => {
                span_ok(src, e.name_span, "name");
                assert_eq!(&src[e.name_span.start..e.name_span.end], e.tag, "{src:?}");
                assert_eq!(e.name_span.start, s.start + 1, "{src:?}");
                for a in &e.attrs {
                    span_ok(src, a.span, "attribute");
                    assert!(a.span.start >= e.name_span.end);
                    assert!(
                        src[a.span.start..a.span.end].starts_with(&a.name),
                        "{src:?}"
                    );
                }
                if !e.closed {
                    assert!(
                        d.diagnostics
                            .iter()
                            .any(|x| x.code == "unclosed-tag" && x.span == e.name_span),
                        "open <{}> has no unclosed-tag diagnostic in {src:?}",
                        e.tag
                    );
                }
                check_nodes(src, d, &e.children, s, last);
            }
            Node::Text(t) => {
                assert!(s.start < s.end, "empty text node in {src:?}");
                assert!(t.complete || last, "growing text before the end in {src:?}");
                if !t.complete {
                    assert_eq!(s.end, d.consumed, "{src:?}");
                }
            }
            Node::Expr(x) => {
                // A comment right after the expression joins its span.
                let own = format!("{{{}}}", x.src);
                let text = &src[s.start..s.end];
                assert!(text.starts_with(&own), "{src:?}");
                assert!(only_comments(&text[own.len()..]), "{src:?}");
            }
            _ => unreachable!("a node kind this test does not know"),
        }
    }
}

/// Whether `s` is nothing but whole comments, back to back.
fn only_comments(mut s: &str) -> bool {
    // As the scanner reads it, `<!-->` is a whole comment.
    while s.starts_with("<!--") {
        let Some(e) = s.find("-->") else {
            return false;
        };
        s = &s[e + 3..];
    }
    s.is_empty()
}

fn check_document(src: &str, d: &Document) {
    assert!(
        d.consumed <= src.len() && src.is_char_boundary(d.consumed),
        "{src:?}"
    );
    for x in &d.diagnostics {
        span_ok(src, x.span, x.code);
    }
    // A cut tag may span past `consumed`.
    check_nodes(src, d, &d.nodes, Span::new(0, src.len()), true);
}

const ATOMS: &[&str] = &[
    "<",
    ">",
    "/",
    "/>",
    "View",
    "Text",
    "Code",
    "Markdown",
    " ",
    "\n",
    "=",
    "\"",
    "'",
    "{",
    "}",
    "(",
    "]",
    "a",
    "<!--",
    "-->",
    "-",
    "!",
    "&amp;",
    "&lt",
    "x={1}",
    "</",
    "</Code>",
    "<Code>",
    "é",
    "\u{1F600}",
    "\u{a0}",
    "\\",
    "日本",
];

fn generated(count: usize, seed: u64) -> Vec<String> {
    let mut seed = seed;
    (0..count)
        .map(|_| {
            let mut s = String::new();
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let n = (seed % 24) as usize;
            for k in 0..n {
                let r = seed.rotate_left(k as u32 * 7) ^ (k as u64).wrapping_mul(0x9e37_79b9);
                s.push_str(ATOMS[(r % ATOMS.len() as u64) as usize]);
            }
            s
        })
        .collect()
}

#[test]
fn spans_hold_for_generated_input() {
    for src in generated(20_000, 0x5eed) {
        check_document(&src, &parse(&src));
    }
}

#[test]
fn a_stream_fed_by_character_matches_a_parse_of_every_prefix() {
    for src in generated(3_000, 0xfeed_f00d) {
        let mut s = Stream::new();
        for (at, ch) in src.char_indices() {
            let prefix = &src[..at + ch.len_utf8()];
            s.advance(prefix);
            let d = s.document();
            assert_eq!(d, parse(prefix), "{prefix:?}");
            check_document(prefix, &d);
            assert_eq!(s.len(), prefix.len());
            assert_eq!(s.consumed(), d.consumed);
        }
    }
}

#[test]
fn multibyte_text_is_cut_only_between_characters() {
    let src = "<View title=\"née ✓\">日本語 &amp; émoji \u{1F600}<Text>ü</Text>ß</View>";
    let mut s = Stream::new();
    for (at, ch) in src.char_indices() {
        let prefix = &src[..at + ch.len_utf8()];
        s.advance(prefix);
        assert_eq!(s.document(), parse(prefix));
        check_document(prefix, &s.document());
    }
    let d = s.into_document();
    let v = el(&d.nodes[0]);
    assert_eq!(
        v.attr("title").map(|a| &a.value),
        Some(&AttrValue::Str("née ✓".into()))
    );
    assert_eq!(text(&v.children[0]), "日本語 & émoji \u{1F600}");
    assert_eq!(text(&v.children[2]), "ß");
    assert!(d.diagnostics.is_empty());
}

#[test]
fn non_ascii_where_a_name_is_expected() {
    let d = parse("<é>x</é>");
    assert_eq!(codes(&d), ["stray-lt", "stray-close"]);
    assert_eq!(text(&d.nodes[0]), "é>x");
    let d = parse("<A é ö=\"1\" b>x</A>");
    let a = el(&d.nodes[0]);
    assert_eq!(a.attrs.len(), 1);
    assert_eq!(a.attrs[0].name, "b");
    assert!(a.closed);
    for x in d.diagnostics.iter().filter(|x| x.code == "bad-attribute") {
        span_ok("<A é ö=\"1\" b>x</A>", x.span, "bad-attribute");
    }
    assert!(codes(&d).contains(&"bad-attribute"));
}

#[test]
fn line_col_counts_characters_and_clamps() {
    assert_eq!(line_col("", 0), (1, 1));
    assert_eq!(line_col("", 9), (1, 1));
    let src = "aé\n日本x";
    assert_eq!(line_col(src, 1), (1, 2));
    // Inside 'é' (bytes 1..3): the position of the character itself.
    assert_eq!(line_col(src, 2), (1, 2));
    assert_eq!(line_col(src, 3), (1, 3));
    assert_eq!(line_col(src, 4), (2, 1));
    assert_eq!(line_col(src, 5), (2, 1));
    assert_eq!(line_col(src, 7), (2, 2));
    assert_eq!(line_col(src, 10), (2, 3));
    assert_eq!(line_col(src, src.len()), (2, 4));
    assert_eq!(line_col(src, usize::MAX), (2, 4));
    assert_eq!(line_col("a\n\n", 3), (3, 1));
}

#[test]
fn quotes_and_braces_in_attribute_values() {
    let src = r#"<A a="it's {x} > /> </A>" b='say "hi"' c={f("}", '>') + {k: [1]}.k[0]} d="" e={x > 1} f="&quot;&lt;&amp;lt;" g={"&amp;"} h = "spaced" i:j-k_l/>"#;
    let d = parse(src);
    assert!(d.diagnostics.is_empty(), "{:?}", d.diagnostics);
    assert_eq!(d.nodes.len(), 1);
    let a = el(&d.nodes[0]);
    assert!(a.closed && a.children.is_empty());
    let val = |n: &str| a.attr(n).map(|x| x.value.clone());
    assert_eq!(val("a"), Some(AttrValue::Str("it's {x} > /> </A>".into())));
    assert_eq!(val("b"), Some(AttrValue::Str("say \"hi\"".into())));
    assert_eq!(
        val("c"),
        Some(AttrValue::Expr(r#"f("}", '>') + {k: [1]}.k[0]"#.into()))
    );
    assert_eq!(val("d"), Some(AttrValue::Str(String::new())));
    assert_eq!(val("e"), Some(AttrValue::Expr("x > 1".into())));
    assert_eq!(val("f"), Some(AttrValue::Str("\"<&lt;".into())));
    assert_eq!(val("g"), Some(AttrValue::Expr("\"&amp;\"".into())));
    assert_eq!(val("h"), Some(AttrValue::Str("spaced".into())));
    assert_eq!(val("i:j-k_l"), Some(AttrValue::Flag));
    let h = a.attr("h").expect("h");
    assert_eq!(&src[h.span.start..h.span.end], "h = \"spaced\"");
    check_document(src, &d);
}

#[test]
fn escaped_quotes_inside_expression_strings() {
    let d = parse(r#"<A v={"a\"}" + '\'}'}>{"\\"}{'}'}</A>"#);
    let a = el(&d.nodes[0]);
    assert_eq!(
        a.attrs[0].value,
        AttrValue::Expr(r#""a\"}" + '\'}'"#.into())
    );
    assert!(matches!(&a.children[0], Node::Expr(x) if x.src == r#""\\""#));
    assert!(matches!(&a.children[1], Node::Expr(x) if x.src == "'}'"));
    assert!(a.closed && d.diagnostics.is_empty());
}

#[test]
fn the_last_duplicate_attribute_wins_and_moves_to_the_end() {
    let d = parse("<A x=\"1\" y x={2} y=\"3\" x/>");
    let a = el(&d.nodes[0]);
    let got: Vec<_> = a
        .attrs
        .iter()
        .map(|x| (x.name.as_str(), &x.value))
        .collect();
    assert_eq!(
        got,
        [("y", &AttrValue::Str("3".into())), ("x", &AttrValue::Flag)]
    );
    assert_eq!(codes(&d), ["duplicate-attribute"; 3]);
    // Names are case-sensitive, so these are two attributes.
    let d = parse("<A x X/>");
    assert_eq!(el(&d.nodes[0]).attrs.len(), 2);
    assert!(d.diagnostics.is_empty());
}

#[test]
fn a_tag_cut_inside_an_attribute_shows_only_complete_ones() {
    let cases: &[(&str, &[&str])] = &[
        ("<A x=\"1\" y", &["x"]),
        ("<A x=\"1\" y ", &["x"]),
        ("<A x=\"1\" y=", &["x"]),
        ("<A x=\"1\" y= ", &["x"]),
        ("<A x=\"1\" y=\"2", &["x"]),
        ("<A x=\"1\" y='2\"", &["x"]),
        ("<A x=\"1\" y={a[\"}\"", &["x"]),
        ("<A x=\"1\" y=bare", &["x"]),
        ("<A x=\"1\" y /", &["x", "y"]),
        ("<A x=\"1\" y=\"2\"", &["x", "y"]),
        ("<A ", &[]),
        ("<A/", &[]),
    ];
    for (src, names) in cases {
        let d = parse(src);
        assert_eq!(d.consumed, 0, "{src:?}");
        let a = el(&d.nodes[0]);
        let got: Vec<_> = a.attrs.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(&got, names, "{src:?}");
        assert!(!a.closed);
        assert_eq!(codes(&d), ["unclosed-tag"], "{src:?}");
    }
    // A name running to the end may still grow: nothing is shown.
    assert!(parse("<A").nodes.is_empty());
    assert!(parse("<").nodes.is_empty());
}

#[test]
fn an_unquoted_value_is_dropped_and_the_tag_survives() {
    let d = parse("<A x=1 y=é/>z<B w=/><C v=>t</C>");
    assert_eq!(codes(&d), ["unquoted-value"; 4]);
    assert_eq!(d.nodes.len(), 4);
    assert!(el(&d.nodes[0]).attrs.is_empty() && el(&d.nodes[0]).closed);
    assert_eq!(text(&d.nodes[1]), "z");
    assert!(el(&d.nodes[2]).closed);
    assert_eq!(text(&el(&d.nodes[3]).children[0]), "t");
}

#[test]
fn tags_left_open_are_closed_by_an_ancestor_or_the_end() {
    let src = "<A><B><C>x</A>y<D><E>z";
    let d = parse(src);
    assert_eq!(codes(&d), ["unclosed-tag"; 4]);
    let a = el(&d.nodes[0]);
    assert!(a.closed);
    assert_eq!(a.span, Span::new(0, 14));
    let b = el(&a.children[0]);
    let c = el(&b.children[0]);
    assert!(!b.closed && !c.closed);
    // Both end where the closing tag of the ancestor starts.
    assert_eq!((b.span.end, c.span.end), (10, 10));
    assert_eq!(text(&c.children[0]), "x");
    assert_eq!(text(&d.nodes[1]), "y");
    let e = el(&el(&d.nodes[2]).children[0]);
    assert_eq!(e.span.end, src.len());
    assert!(matches!(&e.children[0], Node::Text(t) if !t.complete && t.text == "z"));
    assert!(d.diagnostics[0].message.contains("<C> closed by </A>"));
    assert!(d.diagnostics[3].message.contains("<D> is not closed"));
    check_document(src, &d);
}

#[test]
fn closing_tags_match_by_exact_name() {
    let d = parse("<a><A>x</a></A></ A ></>< /A>");
    let a = el(&d.nodes[0]);
    assert_eq!(a.tag, "a");
    assert!(a.closed && !el(&a.children[0]).closed);
    let c = codes(&d);
    assert_eq!(
        c.iter().filter(|c| **c == "stray-close").count(),
        3,
        "{c:?}"
    );
    assert_eq!(c.iter().filter(|c| **c == "stray-lt").count(), 1, "{c:?}");
    // Spaces around the name of a closing tag are allowed.
    let d = parse("<A>x</ A >");
    assert!(el(&d.nodes[0]).closed && d.diagnostics.is_empty());
}

#[test]
fn comments_at_their_edges() {
    for src in [
        "<!---->",
        "<!-->",
        "<!--->",
        "<!-- -- > <A> {x --><!----><!-- \n -->",
    ] {
        let d = parse(src);
        assert_eq!((d.nodes.len(), d.consumed), (0, src.len()), "{src:?}");
        assert!(d.diagnostics.is_empty(), "{src:?}");
    }
    // Text on both sides of a comment is one node: the comment adds nothing to it.
    let d = parse("<T>a<!-- x -->b</T>");
    let t = el(&d.nodes[0]);
    assert_eq!(t.children.len(), 1);
    assert_eq!(text(&t.children[0]), "ab");
    // A comment the input has not finished hides everything after its start; the text
    // before it is shown but not yet complete.
    for src in [
        "<T>a<!",
        "<T>a<!-",
        "<T>a<!--",
        "<T>a<!-- </T> --",
        "<T>a<!-- </T> --!>",
    ] {
        let d = parse(src);
        let t = el(&d.nodes[0]);
        assert_eq!(t.children.len(), 1, "{src:?}");
        assert_eq!(text(&t.children[0]), "a", "{src:?}");
    }
    // Only `<!--` opens a comment.
    let d = parse("<T><!x><!-x></T>");
    assert_eq!(codes(&d), ["stray-lt", "stray-lt"]);
    // Inside a literal body a comment is text.
    let d = parse("<Code><!-- kept --></Code>");
    assert_eq!(text(&el(&d.nodes[0]).children[0]), "<!-- kept -->");
}

#[test]
fn literal_bodies_at_their_edges() {
    let body = |src: &str| -> Vec<(String, bool)> {
        el(&parse(src).nodes[0])
            .children
            .iter()
            .map(|n| match n {
                Node::Text(t) => (t.text.clone(), t.complete),
                other => panic!("{other:?}"),
            })
            .collect()
    };
    assert!(body("<Code></Code>").is_empty());
    assert!(body("<Code>").is_empty());
    assert!(body("<Code/>").is_empty());
    assert_eq!(body("<Code> </Code>"), [(" ".to_string(), true)]);
    assert_eq!(body("<Code>a</Code"), [("a".to_string(), false)]);
    assert_eq!(body("<Code>a<"), [("a".to_string(), false)]);
    assert_eq!(body("<Code>a</Cox"), [("a</Cox".to_string(), false)]);
    assert_eq!(
        body("<Code>a</code></Code>"),
        [("a</code>".to_string(), true)]
    );
    assert_eq!(
        body("<Code>{a} <Code> &lt;/Code&gt; <!--</Code>"),
        [("{a} <Code> </Code> <!--".to_string(), true)]
    );
    assert_eq!(body("<Code>é</Co"), [("é".to_string(), false)]);
    // The part held back is not counted as consumed.
    assert_eq!(parse("<Code>ab</Co").consumed, 8);
    // After a self-closed literal element the text is ordinary again.
    let d = parse("<Code/>a  {b}");
    assert_eq!(text(&d.nodes[1]), "a ");
    assert!(matches!(&d.nodes[2], Node::Expr(x) if x.src == "b"));
    // Attributes of a literal element are still read.
    let d = parse("<Code lang={l} wrap>x</Code>y");
    let c = el(&d.nodes[0]);
    assert_eq!((c.attrs.len(), c.closed, text(&d.nodes[1])), (2, true, "y"));
}

#[test]
fn text_whitespace_and_entities() {
    let d = parse("<T>\n  a \t b\n  {x}\n  c  <U/>  \n  </T>");
    let t = el(&d.nodes[0]);
    assert_eq!(text(&t.children[0]), " a b ");
    assert_eq!(text(&t.children[2]), " c ");
    assert_eq!(t.children.len(), 4, "whitespace alone leaves no node");
    let d = parse(
        "<T>&amp;lt; &amp;amp; &lt;&gt;&quot;&apos;&lbrace;&rbrace; &bogus; &AMP; & &#60;</T>",
    );
    assert_eq!(
        text(&el(&d.nodes[0]).children[0]),
        "&lt; &amp; <>\"'{} &bogus; &AMP; & &#60;"
    );
    assert!(d.diagnostics.is_empty());
    // An entity is read only once it is whole.
    let d = parse("<T>a &am");
    assert_eq!(text(&el(&d.nodes[0]).children[0]), "a &am");
    // A closing brace alone is text; an empty expression is dropped with a warning.
    let d = parse("<T>a } b {} { } c</T>");
    let t = el(&d.nodes[0]);
    assert_eq!(
        (text(&t.children[0]), text(&t.children[1])),
        ("a } b ", " c")
    );
    assert_eq!(codes(&d), ["empty-expression"; 2]);
}

#[test]
fn nesting_at_the_limit() {
    let open = "<C>".repeat(MAX_DEPTH);
    let close = "</C>".repeat(MAX_DEPTH);
    let depth = |d: &Document| {
        let mut e = el(&d.nodes[0]);
        let mut n = 1;
        while let Some(Node::Element(c)) = e.children.first() {
            e = c;
            n += 1;
        }
        n
    };
    let d = parse(&format!("{open}{close}"));
    assert!(d.diagnostics.is_empty());
    assert_eq!(depth(&d), MAX_DEPTH);
    let src = format!("{open}<X><Code>{{a}}</Code></X>{close}after");
    let d = parse(&src);
    assert_eq!(codes(&d), ["too-deep"; 2]);
    assert_eq!(depth(&d), MAX_DEPTH);
    assert!(el(&d.nodes[0]).closed);
    assert_eq!(text(&d.nodes[1]), "after");
    check_document(&src, &d);
}

#[test]
fn repeated_and_shorter_input_leaves_a_stream_unchanged() {
    let src = "<View><Text a=\"1\">hé</Text><Code>x</Co";
    let mut s = Stream::new();
    assert!(s.is_empty());
    s.advance("");
    assert_eq!(s.document(), Document::default());
    assert!(matches!(s.cut(), Cut::None));
    s.advance(src);
    let before = s.document();
    s.advance(src);
    s.advance("<View>");
    s.advance("");
    assert_eq!(s.document(), before);
    assert_eq!(s.document(), s.document());
    assert_eq!((s.len(), s.consumed()), (src.len(), src.len() - 4));
    assert!(matches!(s.cut(), Cut::Text(t) if t.text == "x" && !t.complete));
    assert_eq!(s.open().len(), 2);
    assert!(s.top().is_empty());
}

#[test]
fn a_cloned_stream_goes_its_own_way() {
    let mut a = Stream::new();
    a.advance("<View><Text>one");
    let mut b = a.clone();
    a.advance("<View><Text>one</Text><Badge/>");
    b.advance("<View><Text>one two</Text></View>tail");
    assert_eq!(a.document(), parse("<View><Text>one</Text><Badge/>"));
    assert_eq!(b.document(), parse("<View><Text>one two</Text></View>tail"));
    fn shareable<T: Send + Sync + 'static>() {}
    shareable::<Stream>();
    let doc = std::thread::scope(|sc| {
        let h = sc.spawn(|| a.document());
        let here = a.document();
        assert_eq!(h.join().expect("thread"), here);
        here
    });
    assert_eq!(doc, a.into_document());
}

#[test]
fn the_cut_and_its_diagnostics_follow_the_input() {
    let mut s = Stream::new();
    s.advance("<View><Text ! a=\"1\" a");
    assert!(matches!(s.cut(), Cut::Element(e) if e.tag == "Text" && e.attrs.len() == 1));
    assert!(s.diagnostics().is_empty());
    assert_eq!(s.cut_diagnostics().len(), 1);
    assert_eq!(
        codes(&s.document()),
        ["bad-attribute", "unclosed-tag", "unclosed-tag"]
    );
    s.advance("<View><Text ! a=\"1\" a=\"2\">");
    assert!(matches!(s.cut(), Cut::None));
    assert!(s.cut_diagnostics().is_empty());
    let c: Vec<_> = s.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(c, ["bad-attribute", "duplicate-attribute"]);
    s.advance("<View><Text ! a=\"1\" a=\"2\">x</Text></View>  ");
    assert!(matches!(s.cut(), Cut::None));
    assert!(s.open().is_empty());
    assert_eq!(s.top().len(), 1);
    assert_eq!(s.consumed(), s.len());
}

#[test]
fn large_flat_input() {
    let n = 50_000;
    let src = "<View>".to_string() + &"<Text a=\"1\">é</Text>< {x}".repeat(n) + "</View>";
    let d = parse(&src);
    assert_eq!(el(&d.nodes[0]).children.len(), 2 * n);
    assert_eq!(d.diagnostics.len(), n);
    assert_eq!(d.consumed, src.len());
    let long = "<T>".to_string() + &"wörd ".repeat(200_000);
    let d = parse(&long);
    assert_eq!(text(&el(&d.nodes[0]).children[0]).len(), long.len() - 3);
    let closes = "</C>".repeat(100_000);
    assert_eq!(parse(&closes).diagnostics.len(), 100_000);
}
