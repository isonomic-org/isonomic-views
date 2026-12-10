// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks on the layout additions: `Stack`, `Sticky`, `Grid min` and `tracks`, `ScrollArea
//! direction`, and the class words and prefixes that go with them.

use views_catalog::check;

fn codes(body: &str) -> Vec<String> {
    let src = format!(r#"<View version="0.1">{body}</View>"#);
    check(&src)
        .diagnostics
        .into_iter()
        .map(|d| d.code)
        .collect()
}

#[test]
fn layout_views_check_clean() {
    for body in [
        r#"<Stack><Col class="w-48 aspect-16/9" /><Col class="place-bottom-end"><Badge>new</Badge></Col></Stack>"#,
        r#"<Grid tracks="1fr 2fr"><Text class="w-full">a</Text></Grid>"#,
        r#"<Grid min="32" cols={4}><Text class="row-span-2 md:col-span-2">a</Text></Grid>"#,
        r#"<Grid cols={{ base: 1, md: 2, lg: 4 }} class="gap-2 md:gap-4"><Text>a</Text></Grid>"#,
        r#"<ScrollArea direction="both" class="max-h-64 sm:max-h-96"><Sticky><Text>head</Text></Sticky><Text>a</Text></ScrollArea>"#,
        r#"<Col class="min-h-24 max-h-48 lg:min-h-32"><Text>a</Text></Col>"#,
    ] {
        let got = codes(body);
        assert!(got.is_empty(), "{body}: {got:?}");
    }
}

#[test]
fn bad_layout_values_are_reported() {
    for (body, code) in [
        (
            r#"<Grid tracks="1fr 7fr"><Text>a</Text></Grid>"#,
            "bad-value",
        ),
        (
            r#"<Grid tracks="200px 1fr"><Text>a</Text></Grid>"#,
            "bad-value",
        ),
        (r#"<Grid tracks=""><Text>a</Text></Grid>"#, "bad-value"),
        (r#"<Grid min="17"><Text>a</Text></Grid>"#, "bad-value"),
        (
            r#"<ScrollArea direction="sideways"><Text>a</Text></ScrollArea>"#,
            "bad-value",
        ),
        (r#"<Col><Sticky><Text>a</Text></Sticky></Col>"#, "misplaced"),
        (r#"<Col class="place-middle" />"#, "bad-class"),
        (r#"<Col class="xl:gap-2" />"#, "bad-class"),
        (
            r#"<Grid tracks="1fr 2fr" cols={3}><Text>a</Text></Grid>"#,
            "ignored-prop",
        ),
        (
            r#"<Grid tracks="1fr 2fr" min="32"><Text>a</Text></Grid>"#,
            "ignored-prop",
        ),
        (
            r#"<Grid tracks="1fr 2fr"><Text class="md:row-span-2">a</Text></Grid>"#,
            "ignored-prop",
        ),
    ] {
        let got = codes(body);
        assert!(got.iter().any(|c| c == code), "{body}: {got:?}");
    }
}

#[test]
fn a_bad_tracks_value_ignores_nothing() {
    for body in [
        r#"<Grid tracks="1fr 7fr" cols={3}><Text>a</Text></Grid>"#,
        r#"<Grid tracks="200px" min="32"><Text class="row-span-2">a</Text></Grid>"#,
    ] {
        let got = codes(body);
        assert!(got.iter().any(|c| c == "bad-value"), "{body}: {got:?}");
        assert!(!got.iter().any(|c| c == "ignored-prop"), "{body}: {got:?}");
    }
}

#[test]
fn the_guide_names_the_new_words() {
    let guide = views_catalog::authoring_guide(&[]);
    for word in [
        "Stack", "Sticky", "tracks", "place-", "aspect-", "max-h-N", "md:",
    ] {
        assert!(guide.contains(word), "{word}");
    }
}
