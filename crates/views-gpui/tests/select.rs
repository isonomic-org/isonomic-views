// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Headless UI tests for the text of a view: selecting it, copying it, and cutting it to a
//! number of lines.
//!
//! Like `live.rs`, this file has its own `main`: the UI platform must be created on the main
//! thread.

use std::sync::Arc;

use ui::{
    AnyWindowHandle, AppContext, Bounds, Entity, HeadlessAppContext, Pixels, Point, WindowBounds,
    WindowOptions,
    assets::AllAssets,
    base::{TextSelection, input::Copy},
    point, px, size,
    test::TestWindowExt,
};
use views_expr::Value;
use views_gpui::ViewPane;

const SRC: &str = r#"<View version="0.1" local={{ n: 0 }}>
  <Heading>Release notes</Heading>
  <Text>Seats cost <Strong>forty nine</Strong> dollars, see <Link onClick={set(local.n, local.n + 1)}>the terms</Link>.</Text>
  <Code>let x = 1;</Code>
  <Button>Save</Button>
  <Text class="select-none">Not for copying</Text>
  <Col class="select-none"><Text class="select-text">Copy me again</Text></Col>
</View>"#;

/// A code block is copied with its own copy button: the library's code block draws its text
/// outside the window's selection, so a drag across the view passes over it.
const ALL: &str = "Release notes\nSeats cost forty nine dollars, see the terms.\nCopy me again";

struct Shown {
    cx: HeadlessAppContext,
    h: AnyWindowHandle,
    pane: Entity<ViewPane>,
}

impl Shown {
    fn new() -> Self {
        Self::with(SRC)
    }

    fn with(src: &'static str) -> Self {
        let mut cx = HeadlessAppContext::with_platform(
            ui::platform::current_platform(true).text_system(),
            Arc::new(AllAssets),
            ui::platform::current_headless_renderer,
        );
        cx.update(ui::init);
        let (h, pane) = cx
            .update(|cx| {
                ui::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds {
                            origin: Default::default(),
                            size: size(px(720.), px(900.)),
                        })),
                        focus: false,
                        show: false,
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| ViewPane::new(src)),
                )
            })
            .expect("window");
        let mut s = Self { cx, h, pane };
        s.frame();
        s
    }

    fn frame(&mut self) {
        self.cx
            .update_window(self.h, |_, window, cx| window.render_frame(cx))
            .expect("frame");
    }

    /// Press at `from`, move to `to`, release; then the selected text.
    fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) -> String {
        self.cx
            .update_window(self.h, |_, window, cx| window.drag(from, to, cx))
            .expect("drag");
        self.frame();
        self.cx
            .update_window(self.h, |_, window, cx| {
                TextSelection::selected_text(window, cx)
            })
            .expect("selection")
    }

    fn clicks(&mut self) -> Value {
        let pane = self.pane.clone();
        self.cx
            .update(|cx| pane.read(cx).runtime().get(&["local".into(), "n".into()]))
    }

    fn link_under(&mut self, at: Point<Pixels>) -> bool {
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).hovered_link().is_some()) && self.drag(at, at).is_empty()
    }
}

/// The vertical middle of the paragraph: the view's padding, the heading and the gap above.
const TEXT_Y: f32 = 66.;

fn one_drag_runs_across_blocks_and_skips_controls() {
    let mut s = Shown::new();
    let all = s.drag(point(px(4.), px(4.)), point(px(716.), px(896.)));
    assert_eq!(all, ALL);
    assert_eq!(s.clicks(), Value::Num(0.0), "the drag crossed a link");
    // Copy puts the same text on the clipboard.
    s.cx.update(|cx| cx.write_to_clipboard(ui::ClipboardItem::new_string("before".into())));
    s.cx.update_window(s.h, |_, window, cx| {
        window.dispatch_action(Box::new(Copy), cx)
    })
    .expect("copy");
    s.cx.run_until_parked();
    let copied =
        s.cx.update(|cx| cx.read_from_clipboard().and_then(|c| c.text()));
    assert_eq!(copied.as_deref(), Some(ALL));
    // A press on blank space clears it.
    let blank = point(px(700.), px(880.));
    assert_eq!(s.drag(blank, blank), "");
}

fn a_drag_inside_a_paragraph_selects_part_of_it() {
    let mut s = Shown::new();
    let part = s.drag(point(px(40.), px(TEXT_Y)), point(px(120.), px(TEXT_Y)));
    assert!(!part.is_empty() && part.len() < 20, "selected {part:?}");
    assert!(
        "Seats cost forty nine dollars".contains(&part),
        "selected {part:?}"
    );
}

fn a_click_follows_a_link_and_a_drag_on_it_selects() {
    let mut s = Shown::new();
    // Walk right along the paragraph until the pointer is over the link.
    let mut x = 100.;
    loop {
        x += 6.;
        assert!(x < 500., "the link was never under the pointer");
        let at = point(px(x), px(TEXT_Y));
        let before = s.clicks();
        s.drag(at, at);
        if s.clicks() != before {
            break;
        }
    }
    assert_eq!(s.clicks(), Value::Num(1.0), "the click followed the link");
    let at = point(px(x + 2.), px(TEXT_Y));
    assert!(s.link_under(at));
    let n = s.clicks();
    let part = s.drag(at, point(px(x + 40.), px(TEXT_Y)));
    assert!(
        !part.is_empty() && "the terms.".contains(&part),
        "selected {part:?}"
    );
    assert_eq!(
        s.clicks(),
        n,
        "a drag that selects does not follow the link"
    );
}

/// Markdown is drawn by the library's own text view; it takes its place in the selection
/// between the text the renderer draws, with one line break on each side.
fn markdown_is_selected_in_its_place_between_other_text() {
    let mut s = Shown::with(
        r#"<View version="0.1">
  <Text>Before the note</Text>
  <Markdown>A **bold** claim.</Markdown>
  <Text>After the note</Text>
</View>"#,
    );
    s.cx.run_until_parked();
    s.frame();
    let all = s.drag(point(px(20.), px(20.)), point(px(716.), px(200.)));
    assert_eq!(all, "Before the note\nA bold claim.\nAfter the note");
    // A drag straight down the blank edge beside the text selects the lines it passes.
    let down = s.drag(point(px(700.), px(4.)), point(px(700.), px(200.)));
    assert_eq!(down, all);
}

/// A list and a code block in a `Markdown` body join one drag in reading order, one line break
/// between blocks and between list items.
fn one_drag_runs_through_the_blocks_of_markdown() {
    let mut s = Shown::with(
        "<View version=\"0.1\">\n  <Text>Before</Text>\n  <Markdown>- one\n- two\n\n```\nlet a = 1;\n```</Markdown>\n  <Text>After</Text>\n</View>",
    );
    s.cx.run_until_parked();
    s.frame();
    let all = s.drag(point(px(4.), px(4.)), point(px(716.), px(896.)));
    assert_eq!(all, "Before\none\ntwo\nlet a = 1;\nAfter");
}

/// `select-none` holds for a `Markdown` body as for any other text: in a subtree that opted
/// out, or on the body itself, it is left out; `select-text` inside such a subtree takes it
/// back.
fn markdown_that_opted_out_is_not_selected() {
    let mut s = Shown::with(
        r#"<View version="0.1">
  <Col class="select-none"><Markdown>Not for **copying**</Markdown></Col>
  <Markdown class="select-none">Nor this</Markdown>
  <Col class="select-none"><Markdown class="select-text">Copy *this*</Markdown></Col>
  <Text>Copy me</Text>
</View>"#,
    );
    s.cx.run_until_parked();
    s.frame();
    let all = s.drag(point(px(4.), px(4.)), point(px(716.), px(896.)));
    assert_eq!(all, "Copy this\nCopy me");
}

/// A cell too narrow for its text is cut with an ellipsis. The selection follows what is
/// drawn, also where the cut falls inside text that is not plain ASCII.
fn text_cut_to_fit_is_selected_as_it_is_drawn() {
    let mut s = Shown::with(
        r#"<View version="0.1">
  <Row class="w-48">
    <Table
      columns={[{ key: "a", label: "Ä" }, { key: "b", label: "Ö" }]}
      rows={[{ a: "Żółć gęślą jaźń, zażółć gęślą jaźń", b: "日本語のテキストは長いです、とても長いです" }]}
    />
  </Row>
</View>"#,
    );
    for x in (10..200).step_by(7) {
        let part = s.drag(point(px(20.), px(30.)), point(px(x as f32), px(70.)));
        assert!(part.is_char_boundary(part.len()));
    }
    let all = s.drag(point(px(20.), px(30.)), point(px(400.), px(70.)));
    assert!(
        all.contains('…'),
        "the cut text keeps its ellipsis: {all:?}"
    );
    assert!(all.starts_with("Ä\nÖ\nŻ"), "selected {all:?}");
}

fn a_link_in_text_that_cannot_be_selected_still_works() {
    let mut s = Shown::with(
        r#"<View version="0.1" local={{ n: 0 }}>
  <Text class="select-none"><Link onClick={set(local.n, local.n + 1)}>Open the terms</Link> first</Text>
</View>"#,
    );
    let at = point(px(40.), px(28.));
    assert_eq!(
        s.drag(at, point(px(140.), px(28.))),
        "",
        "nothing to select"
    );
    assert_eq!(s.clicks(), Value::Num(0.0), "the pointer left the link");
    s.drag(at, at);
    assert_eq!(s.clicks(), Value::Num(1.0), "the click followed the link");
}

impl Shown {
    fn clamped(&mut self) -> (usize, usize) {
        // A paint reports what was cut; the frame after it draws the link.
        self.cx.run_until_parked();
        self.frame();
        self.frame();
        let pane = self.pane.clone();
        self.cx.update(|cx| pane.read(cx).clamp_counts())
    }
}

fn long_text_is_cut_and_the_reader_can_open_it() {
    let mut s = Shown::with(
        r#"<View version="0.1">
  <Text lines={2} expandable>The quick brown fox jumps over the lazy dog, and then it does it again, and again, because a clamp needs more text than two lines can hold, so this sentence keeps going well past the edge of the window and round onto a third and a fourth line.</Text>
  <Text lines={2} expandable more="All of it">Short.</Text>
  <Text lines={0}>Not clamped by a wrong value.</Text>
</View>"#,
    );
    assert_eq!(s.clamped(), (1, 0), "one text is cut; the short one is not");
    let all = point(px(716.), px(896.));
    let cut = s.drag(point(px(20.), px(20.)), all);
    assert!(cut.contains("…\nShort.\nNot"), "selected {cut:?}");
    assert!(!cut.contains("fourth line"), "selected {cut:?}");
    // The link sits under the two lines.
    let link = point(px(30.), px(70.));
    s.drag(link, link);
    assert_eq!(s.clamped(), (1, 1), "the click opened the text");
    let open = s.drag(point(px(20.), px(20.)), all);
    assert!(open.contains("a fourth line.\nShort."), "selected {open:?}");
    // Walk down to the link, which moved under the longer text, and close it again.
    let mut y = 70.;
    while s.clamped().1 == 1 {
        y += 8.;
        assert!(y < 300., "Show less was never under the pointer");
        let at = point(px(30.), px(y));
        s.drag(at, at);
    }
    assert_eq!(s.clamped(), (1, 0), "closed, and cut again");
}

const TESTS: &[(&str, fn())] = &[
    (
        "one_drag_runs_through_the_blocks_of_markdown",
        one_drag_runs_through_the_blocks_of_markdown,
    ),
    (
        "markdown_that_opted_out_is_not_selected",
        markdown_that_opted_out_is_not_selected,
    ),
    (
        "long_text_is_cut_and_the_reader_can_open_it",
        long_text_is_cut_and_the_reader_can_open_it,
    ),
    (
        "a_link_in_text_that_cannot_be_selected_still_works",
        a_link_in_text_that_cannot_be_selected_still_works,
    ),
    (
        "text_cut_to_fit_is_selected_as_it_is_drawn",
        text_cut_to_fit_is_selected_as_it_is_drawn,
    ),
    (
        "markdown_is_selected_in_its_place_between_other_text",
        markdown_is_selected_in_its_place_between_other_text,
    ),
    (
        "one_drag_runs_across_blocks_and_skips_controls",
        one_drag_runs_across_blocks_and_skips_controls,
    ),
    (
        "a_drag_inside_a_paragraph_selects_part_of_it",
        a_drag_inside_a_paragraph_selects_part_of_it,
    ),
    (
        "a_click_follows_a_link_and_a_drag_on_it_selects",
        a_click_follows_a_link_and_a_drag_on_it_selects,
    ),
];

fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with('-'));
    let mut failed = Vec::new();
    let mut ran = 0;
    for (name, test) in TESTS {
        if filter.as_deref().is_some_and(|f| !name.contains(f)) {
            continue;
        }
        ran += 1;
        let ok = std::panic::catch_unwind(test).is_ok();
        println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
        if !ok {
            failed.push(*name);
        }
    }
    let verdict = if failed.is_empty() { "ok" } else { "FAILED" };
    println!(
        "\ntest result: {verdict}. {} passed; {} failed",
        ran - failed.len(),
        failed.len()
    );
    if !failed.is_empty() {
        std::process::exit(1);
    }
}
