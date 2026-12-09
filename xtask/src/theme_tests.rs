// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the rule 5 check: what it finds, what it leaves alone, and the real renderer.

use super::*;

/// What `scan_source` finds in one line of code.
fn hits(line: &str) -> Vec<String> {
    scan_source(line)
        .into_iter()
        .map(|h| h.trim_start_matches("1: ").to_string())
        .collect()
}

#[test]
fn a_read_of_the_theme_is_found() {
    assert_eq!(hits("fn f(cx: &App) { let t = cx.theme(); }"), [".theme()"]);
    assert_eq!(hits("use ui::component::ActiveTheme;"), ["ActiveTheme"]);
    assert_eq!(
        hits("fn h(cx: &mut App) { Theme::change(ThemeMode::Dark, None, cx); }"),
        ["Theme", "ThemeMode"]
    );
}

#[test]
fn an_aliased_import_is_found() {
    assert_eq!(hits("use ui::component::Theme as Look;"), ["Theme"]);
    assert_eq!(hits("    Theme as Look,"), ["Theme"]);
}

#[test]
fn a_read_of_a_global_is_found() {
    assert_eq!(
        hits("let t = cx.global::<ui::component::Theme>();"),
        ["Theme", "global::<"]
    );
    assert_eq!(hits("let t = cx.global::<Look>();"), ["global::<"]);
    assert_eq!(
        hits("let t = cx.try_global::<Look>();"),
        ["global::<", "try_global"]
    );
    assert_eq!(hits("Look::global_mut(cx).x = 1;"), ["global_mut"]);
}

#[test]
fn every_theme_and_token_type_is_found() {
    for ty in [
        "ThemeRegistry",
        "ThemeConfig",
        "ThemeSet",
        "ThemeColor",
        "PlotTheme",
        "ScrollbarTheme",
        "HighlightTheme",
        "SemanticThemeTokens",
        "ColorTokens",
        "RadiusTokens",
        "StatusColors",
    ] {
        assert_eq!(hits(&format!("use ui::base::{ty};")), [ty], "{ty}");
    }
    assert!(hits("fn f(t: &Tokens) -> Hsla { t.border }").is_empty());
    assert!(hits("use ui::base::{ColorSwatch, TextSelection};").is_empty());
}

#[test]
fn an_icon_by_name_or_by_path_is_found() {
    assert_eq!(hits("fn g() -> IconName { IconName::Close }"), ["IconName"]);
    assert_eq!(
        hits(r#"Icon::empty().path("icons/close.svg")"#),
        ["an icon by its path"]
    );
    assert_eq!(
        hits(r#"svg().path("icons/search.svg").size_4()"#),
        ["an icon by its path"]
    );
    assert!(hits(r#"img().path("photos/sun.png")"#).is_empty());
}

#[test]
fn code_brought_from_elsewhere_is_found() {
    assert_eq!(hits(r#"include!("theme_reads.rs");"#), ["include!"]);
    assert_eq!(hits(r#"#[path = "../theme.rs"] mod look;"#), ["#[path"]);
}

#[test]
fn comments_and_strings_are_left_out() {
    let text = "// reads cx.theme() through style::tokens\n\
                /// An IconName from style.\n\
                let t = style::tokens(cx); // not cx.theme()\n\
                /* Theme::change\n   and IconName */ let x = 1;\n\
                let s = \"Theme and IconName and cx.theme()\";\n\
                let r = r#\"ActiveTheme \"quoted\" here\"#;\n\
                let q = '\"'; let n = Theme::x;\n\
                fn f<'a>(s: &'a str) -> &'a str { s }\n";
    assert_eq!(scan_source(text), ["8: Theme"]);
}

#[test]
fn style_may_read_the_theme_but_not_hand_it_on() {
    let ok = "use ui::component::{ActiveTheme, Theme};\n\
              pub fn tokens(cx: &App) -> Tokens { let t = cx.theme(); todo!() }\n\
              pub fn icon(n: &str) -> Option<IconName> { None }\n";
    assert!(scan_style(ok).is_empty(), "{:?}", scan_style(ok));
    assert_eq!(
        scan_style("pub use ui::component::Theme as Palette;\n"),
        ["1: Theme made public"]
    );
    assert_eq!(
        scan_style("pub use ui::{\n    assets::IconName as Glyph,\n};\n"),
        ["2: IconName made public"]
    );
    assert_eq!(
        scan_style("pub type Look = ui::component::ThemeMode;\n"),
        ["1: ThemeMode made public"]
    );
}

#[test]
fn only_style_at_the_top_of_src_is_allowed() {
    let src = Path::new("/r/crates/views-gpui/src");
    assert!(allowed(src, &src.join("style.rs")));
    assert!(!allowed(src, &src.join("render.rs")));
    assert!(!allowed(src, &src.join("widgets/style.rs")));
}

#[test]
fn the_renderer_reads_the_theme_only_in_style() {
    let root = crate::root();
    let files = renderer_files(&root);
    assert!(files.len() > 10, "found only {} files", files.len());
    let style =
        std::fs::read_to_string(root.join("crates/views-gpui/src/style.rs")).unwrap_or_default();
    assert!(!scan_source(&style).is_empty(), "style.rs reads the theme");
    let bad = check(&root);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_file_that_reads_the_theme_fails_the_check() {
    let dir = std::env::temp_dir().join(format!("xtask-theme-{}", std::process::id()));
    let src = dir.join("crates/views-gpui/src");
    std::fs::create_dir_all(src.join("widgets")).expect("make dirs");
    std::fs::write(src.join("style.rs"), "fn t(cx: &App) { cx.theme(); }\n").expect("write");
    std::fs::write(
        src.join("widgets/badge.rs"),
        "use ui::assets::IconName;\nfn ok() {}\n",
    )
    .expect("write");
    let bad = check(&dir);
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].ends_with("badge.rs:1: IconName"), "{bad:?}");
}

#[test]
fn style_may_not_hand_it_on_at_any_visibility() {
    for line in [
        "pub(crate) use ui::component::Theme as Look;",
        "pub(super) use ui::component::Theme as Look;",
        "pub(in crate::widgets) use ui::component::Theme as Look;",
        "#[doc(hidden)] pub(crate) use ui::component::Theme as Look;",
        "#[allow(unused)] #[doc(hidden)] pub type Look = ui::component::Theme;",
        "pub ( crate ) use ui::component::Theme as Look;",
    ] {
        assert_eq!(scan_style(line), ["1: Theme made public"], "{line}");
    }
    assert!(scan_style("use ui::component::Theme as Look;").is_empty());
    assert!(scan_style("fn f() { let publish = Theme::x(); }").is_empty());
}

#[test]
fn style_may_not_include_code() {
    assert_eq!(scan_style(r#"include!("more_style.rs");"#), ["1: include!"]);
    assert_eq!(
        scan_style("#[path = \"look.rs\"]\nmod look;\n"),
        ["1: #[path"]
    );
}

#[test]
fn a_name_is_reported_once_per_line() {
    assert_eq!(hits("fn f(a: Theme, b: Theme) -> Theme { a }"), ["Theme"]);
}
