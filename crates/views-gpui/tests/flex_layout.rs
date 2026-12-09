// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rows and columns in a hidden window, measured from what was drawn: `Row wrap`, `Col
//! justify`, how fields and buttons take width in a column and in a row, and a vertical
//! `Divider` inside a row.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod field_support;
mod runner;

use field_support::*;
use ui::{Bounds, Pixels};

/// The view pads its content by 16 px on each side; a row's or a column's gap is 8 px.
const PAD: f32 = 16.;
const GAP: f32 = 8.;

fn view(body: &str) -> String {
    format!(
        "<View version=\"0.1\" local={{{{ a: \"\", b: \"\", c: \"\", d: false }}}}>{body}</View>"
    )
}

fn f(p: Pixels) -> f32 {
    f32::from(p)
}

#[track_caller]
fn near(a: f32, b: f32, what: &str) {
    assert!((a - b).abs() <= 1.0, "{what}: {a} is not {b}");
}

/// A text whose box is registered for measuring: a `Text` holding one link.
fn probe(label: &str, class: &str) -> String {
    format!("<Text class=\"{class}\"><Link>{label}</Link></Text>")
}

/// The boxes of the first `n` texts.
fn texts(s: &mut Shown, n: usize) -> Vec<Bounds<Pixels>> {
    (0..n).map(|i| s.bounds("Text", i)).collect()
}

/// The number of distinct lines the boxes stand on.
fn lines(b: &[Bounds<Pixels>]) -> usize {
    let mut ys: Vec<i32> = b.iter().map(|r| f(r.origin.y).round() as i32).collect();
    ys.dedup();
    ys.len()
}

/// The box of the drawn text field that shows this placeholder.
fn field(s: &mut Shown, placeholder: &str) -> Bounds<Pixels> {
    let all = s.window(|w, _| w.elements());
    all.into_iter()
        .find(|e| e.placeholder() == Some(placeholder))
        .unwrap_or_else(|| panic!("no field with placeholder {placeholder:?}"))
        .bounds()
}

/// Given a `Row wrap` of ten 128 px texts in the 720 px pane, when it is drawn, then they run
/// onto a second line that starts at the left, one gap below the first, and none ends past
/// the pane; without `wrap` they stay on one line.
fn a_wrapping_row_runs_onto_new_lines() {
    let kids: String = (0..10)
        .map(|i| probe(&format!("Item {i}"), "w-32"))
        .collect();
    let mut s = Shown::of(view(&format!("<Row wrap>{kids}</Row>")));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let b = texts(&mut s, 10);
    assert_eq!(lines(&b), 2, "five 128 px items fit on a line of 688 px");
    assert!(b.iter().all(|r| f(r.right()) <= WIDTH - PAD + 1.), "inside");
    let second = b
        .iter()
        .find(|r| f(r.origin.y) > f(b[0].origin.y))
        .expect("a second line");
    near(
        f(second.origin.x),
        PAD,
        "the second line starts at the left",
    );
    near(
        f(second.top()) - f(b[0].bottom()),
        GAP,
        "the gap between lines",
    );
    let mut s = Shown::of(view(&format!("<Row>{kids}</Row>")));
    assert_eq!(lines(&texts(&mut s, 10)), 1, "without wrap, one line");
}

/// Given rows of 1 to 12 texts 96 px wide with `wrap`, when each is drawn, then no text ends
/// past the pane and the texts keep their order: left to right, then down.
fn wrapping_rows_of_any_length_stay_in_order_inside_the_pane() {
    for n in 1..=12usize {
        let kids: String = (0..n).map(|i| probe(&format!("N{i}"), "w-24")).collect();
        let mut s = Shown::of(view(&format!("<Row wrap>{kids}</Row>")));
        let b = texts(&mut s, n);
        for (i, r) in b.iter().enumerate() {
            assert!(
                f(r.right()) <= WIDTH - PAD + 1.,
                "n={n}: item {i} overflows"
            );
            if i > 0 {
                let p = b[i - 1];
                let same_line = (f(r.origin.y) - f(p.origin.y)).abs() <= 1.;
                let later = f(r.origin.y) > f(p.origin.y) + 1.
                    || (same_line && f(r.origin.x) > f(p.origin.x));
                assert!(later, "n={n}: item {i} is out of order");
            }
        }
    }
}

/// Given a 256 px tall `Col` (`h-64`) of two texts, when `justify` is start, end, center or
/// between, then the texts stand at the top, at the bottom, around the middle, or one at
/// each end.
fn col_justify_distributes_down_the_column() {
    let (top, bottom) = (PAD, PAD + 256.);
    for j in ["start", "end", "center", "between"] {
        let mut s = Shown::of(view(&format!(
            "<Col class=\"h-64\" justify=\"{j}\">{}{}</Col>",
            probe("One", ""),
            probe("Two", "")
        )));
        assert!(s.codes().is_empty(), "{j}: {:?}", s.codes());
        let (a, b) = (s.bounds("Text", 0), s.bounds("Text", 1));
        match j {
            "start" => near(f(a.top()), top, "start"),
            "end" => near(f(b.bottom()), bottom, "end"),
            "center" => near(
                (f(a.top()) + f(b.bottom())) / 2.,
                (top + bottom) / 2.,
                "center",
            ),
            _ => {
                near(f(a.top()), top, "between: the first at the top");
                near(f(b.bottom()), bottom, "between: the last at the bottom");
            }
        }
    }
}

/// Given a field in a `Col`, two fields in a `Row` and a button in a `Col`, in a `Card` and
/// at the root, when drawn, then the lone field fills the column, the two share the row
/// equally, and each button keeps its natural width.
fn fields_fill_and_buttons_keep_their_size() {
    let mut s = Shown::of(view(
        r#"<Col><TextField bind={local.a} placeholder="solo" /></Col>
<Row><TextField bind={local.b} placeholder="left" /><TextField bind={local.c} placeholder="right" /></Row>
<Col><Button>Save</Button></Col>
<Card><Button>Save</Button></Card>
<Button>Save</Button>
<Col><For each={[1, 2]} as="it"><Button>Pick</Button></For></Col>
<Card><If when={true}><Button>Again</Button></If></Card>
<Col><If when={false}><Text>no</Text></If><Else><Switch bind={local.d} label="On" /></Else></Col>"#,
    ));
    // The editable box sits a little inside the field's frame, the same on every side.
    let solo = field(&mut s, "solo");
    let inset = f(solo.left()) - PAD;
    assert!((0.0..=16.).contains(&inset), "inset {inset}");
    near(
        f(solo.right()),
        WIDTH - PAD - inset,
        "a field fills a column",
    );
    let (l, r) = (field(&mut s, "left"), field(&mut s, "right"));
    near(f(l.size.width), f(r.size.width), "two fields share a row");
    near(
        f(r.left()) - f(l.left()),
        (WIDTH - 2. * PAD + GAP) / 2.,
        "and fill it together",
    );
    // Inside `For`, `If` and `Else`, which draw nothing, the container around them counts.
    let sw = s.bounds("Switch", 0);
    assert!(
        f(sw.size.width) < 200.,
        "the switch keeps its size, not {}",
        f(sw.size.width)
    );
    // Every button, in reading order: in a column, a card, the root, the two of the `For`,
    // and the card's `If`. The card pads by 16 px inside a one-pixel border.
    let buttons = s.window(|w, _| w.find_all_by_role(ui::Role::Button));
    let lefts = [0., 17., 0., 0., 0., 17.];
    assert_eq!(buttons.len(), lefts.len(), "the buttons");
    for (i, (b, l)) in buttons.iter().zip(lefts).enumerate() {
        let b = b.bounds();
        assert!(
            f(b.size.width) < 120.,
            "button {i} keeps its natural width, not {}",
            f(b.size.width)
        );
        near(f(b.left()), PAD + l, "at the start");
    }
}

/// Given buttons in columns with `align`, and one with a width class, when drawn, then
/// `align` places them (`stretch` fills the column) and the class wins over the natural size.
fn align_and_width_classes_still_place_a_button() {
    let mut s = Shown::of(view(
        r#"<Col align="center"><Button>Go</Button></Col>
<Col align="end"><Button>Go</Button></Col>
<Col align="stretch"><Button>Go</Button></Col>
<Button class="w-full">Go</Button>"#,
    ));
    let inner = WIDTH - 2. * PAD;
    let c = s.bounds("Button", 0);
    near((f(c.left()) + f(c.right())) / 2., WIDTH / 2., "centred");
    near(f(s.bounds("Button", 1).right()), WIDTH - PAD, "at the end");
    near(f(s.bounds("Button", 2).size.width), inner, "stretched");
    near(f(s.bounds("Button", 3).size.width), inner, "w-full");
}

/// Given buttons in a `Col` and a `Card` with an `items-center` or `items-end` class, when
/// drawn, then the class places them, as `align` does.
fn items_classes_place_a_button() {
    let mut s = Shown::of(view(
        r#"<Col class="items-center"><Button>Go</Button></Col>
<Col class="items-end"><Button>Go</Button></Col>
<Card class="items-center"><Button>Go</Button></Card>
<Card class="items-end"><Button>Go</Button></Card>"#,
    ));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let mid = |b: Bounds<Pixels>| (f(b.left()) + f(b.right())) / 2.;
    near(mid(s.bounds("Button", 0)), WIDTH / 2., "a column, centred");
    near(
        f(s.bounds("Button", 1).right()),
        WIDTH - PAD,
        "a column, at the end",
    );
    near(mid(s.bounds("Button", 2)), WIDTH / 2., "a card, centred");
    let card = WIDTH - PAD - 17.;
    near(f(s.bounds("Button", 3).right()), card, "a card, at the end");
}

/// Given a `Menu` and a `Popover` opener beside a `Button` in a column, when drawn, then each
/// keeps its natural width at the start, as the button does.
fn menu_and_popover_openers_keep_their_size_too() {
    let mut s = Shown::of(view(
        r#"<Col><Button>Save</Button><Menu label="Actions"><MenuItem label="Copy" onClick={set(local.a, "x")} /></Menu><Popover label="More"><Text>inside</Text></Popover></Col>"#,
    ));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    for tag in ["Button", "Menu", "Popover"] {
        let b = s.bounds(tag, 0);
        assert!(
            f(b.size.width) < 160.,
            "{tag} keeps its width, not {}",
            f(b.size.width)
        );
        near(f(b.left()), PAD, tag);
    }
}

/// Given a `Row` with a field and a button, when drawn, then the button ends the row and the
/// field takes the space it leaves, up to the gap.
fn a_field_takes_what_a_button_leaves_in_a_row() {
    let mut s = Shown::of(view(
        r#"<Row><TextField bind={local.a} placeholder="query" /><Button>Go</Button></Row>"#,
    ));
    let q = field(&mut s, "query");
    let b = s.bounds("Button", 0);
    near(f(b.right()), WIDTH - PAD, "the button ends the row");
    let inset = f(q.left()) - PAD;
    near(
        f(b.left()) - f(q.right()),
        GAP + inset,
        "the field runs up to the gap",
    );
}

/// Given fields with `w-64` in rows, placed directly and through `If` and `For`, beside a
/// field without a class, when drawn, then each keeps its 256 px and the other field takes
/// the rest of the row.
fn a_width_class_on_a_field_in_a_row_wins() {
    let mut s = Shown::of(view(
        r#"<Row><TextField bind={local.a} placeholder="one" class="w-64" /><TextField bind={local.b} placeholder="rest" /></Row>
<Row><If when={true}><TextField bind={local.a} placeholder="two" class="w-64" /></If><TextField bind={local.b} placeholder="rest2" /></Row>
<Row><For each={[1]} as="it"><TextField bind={local.a} placeholder="three" class="w-64" /></For><TextField bind={local.c} placeholder="rest3" /></Row>"#,
    ));
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    for (sized, rest) in [("one", "rest"), ("two", "rest2"), ("three", "rest3")] {
        let (a, b) = (field(&mut s, sized), field(&mut s, rest));
        let inset = f(a.left()) - PAD;
        near(f(a.size.width) + 2. * inset, 256., sized);
        near(f(b.right()) + inset, WIDTH - PAD, rest);
    }
}

/// Given a `Row` with a button, a `Divider vertical` and a button, when drawn, then the
/// buttons stand on one line with two gaps and a one-pixel line between them; the same in a
/// row with `align="center"` and in a row that wraps.
fn a_vertical_divider_in_a_row_is_a_line_between_two_gaps() {
    let mut plain = Shown::of(view(
        "<Row><Button>Left</Button><Button>Right</Button></Row>",
    ));
    let gap = f(plain.bounds("Button", 1).left()) - f(plain.bounds("Button", 0).right());
    for props in ["", " align=\"center\"", " wrap"] {
        let mut s = Shown::of(view(&format!(
            "<Row{props}><Button>Left</Button><Divider vertical /><Button>Right</Button></Row>"
        )));
        assert!(s.codes().is_empty(), "{props}: {:?}", s.codes());
        let (a, b) = (s.bounds("Button", 0), s.bounds("Button", 1));
        near(f(a.origin.y), f(b.origin.y), "one line");
        near(
            f(b.left()) - f(a.right()),
            2. * gap + 1.,
            "two gaps and a line",
        );
    }
}

fn main() {
    runner::run(
        "flex_layout",
        &[
            (
                "a_wrapping_row_runs_onto_new_lines",
                a_wrapping_row_runs_onto_new_lines,
            ),
            (
                "wrapping_rows_of_any_length_stay_in_order_inside_the_pane",
                wrapping_rows_of_any_length_stay_in_order_inside_the_pane,
            ),
            (
                "col_justify_distributes_down_the_column",
                col_justify_distributes_down_the_column,
            ),
            (
                "fields_fill_and_buttons_keep_their_size",
                fields_fill_and_buttons_keep_their_size,
            ),
            (
                "align_and_width_classes_still_place_a_button",
                align_and_width_classes_still_place_a_button,
            ),
            ("items_classes_place_a_button", items_classes_place_a_button),
            (
                "menu_and_popover_openers_keep_their_size_too",
                menu_and_popover_openers_keep_their_size_too,
            ),
            (
                "a_width_class_on_a_field_in_a_row_wins",
                a_width_class_on_a_field_in_a_row_wins,
            ),
            (
                "a_field_takes_what_a_button_leaves_in_a_row",
                a_field_takes_what_a_button_leaves_in_a_row,
            ),
            (
                "a_vertical_divider_in_a_row_is_a_line_between_two_gaps",
                a_vertical_divider_in_a_row_is_a_line_between_two_gaps,
            ),
        ],
    );
}
