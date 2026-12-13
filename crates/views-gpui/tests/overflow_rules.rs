// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a box does when its content does not fit: a row that does not wrap shares the pane
//! among its children, a `flex-1` text with a long word leaves its neighbour in place,
//! `h-full` with no parent of fixed height is as tall as its content, and a class given
//! twice takes the last value.
//!
//! The UI platform must be created on the main thread, so this file has its own `main`.

mod layout_support;

use layout_support::*;

const W: f32 = 480.;
const PAD: f32 = 16.;

fn view(body: &str) -> String {
    format!("<View version=\"0.1\">{body}</View>")
}

fn texts(n: usize, class: &str) -> String {
    (0..n)
        .map(|i| format!("<Text class=\"{class}\"><Link>Item {i}</Link></Text>"))
        .collect()
}

fn a_row_wider_than_the_pane_never_draws_outside_it() {
    let mut s = Shown::open(&view(&format!("<Row>{}</Row>", texts(10, "w-32"))), W, 400.);
    for i in 0..10 {
        let b = s.bounds("Text", i);
        assert!(
            f(b.right()) <= W - PAD + 1.,
            "item {i} ends at {}",
            f(b.right())
        );
    }
    let (a, b) = (s.bounds("Text", 0), s.bounds("Text", 9));
    assert!(
        (f(a.size.width) - f(b.size.width)).abs() <= 1.,
        "they share alike"
    );
}

fn a_shrink_0_box_keeps_its_width() {
    let body = format!(
        "<Row><Text class=\"w-32 shrink-0\"><Link>Kept</Link></Text>{}</Row>",
        texts(6, "w-32")
    );
    let mut s = Shown::open(&view(&body), W, 400.);
    assert!((f(s.bounds("Text", 0).size.width) - 128.).abs() <= 1.);
    assert!(f(s.bounds("Text", 6).right()) <= W - PAD + 1.);
}

fn a_long_unbroken_text_does_not_push_the_button_out() {
    let long = "x".repeat(300);
    let body = format!(
        "<Row><Text class=\"flex-1\"><Link>{long}</Link></Text><Button>Send</Button></Row>"
    );
    let mut s = Shown::open(&view(&body), W, 600.);
    let b = s.bounds("Button", 0);
    assert!(
        f(b.right()) <= W - PAD + 1.,
        "the button ends at {}",
        f(b.right())
    );
    assert!(f(b.size.width) >= 40., "the button is not squeezed");
    assert!(
        f(s.bounds("Text", 0).right()) <= f(b.left()),
        "the text stops before it"
    );
}

fn a_wrapping_row_keeps_its_items_whole() {
    let body = format!("<Row wrap>{}</Row>", texts(10, "w-32"));
    let mut s = Shown::open(&view(&body), W, 600.);
    for i in 0..10 {
        let b = s.bounds("Text", i);
        assert!(
            (f(b.size.width) - 128.).abs() <= 1.,
            "item {i} keeps 128 px"
        );
    }
}

fn h_full_with_no_fixed_parent_is_its_content_height() {
    let body =
        "<Col class=\"h-full\"><Text><Link>C</Link></Text></Col><Text><Link>After</Link></Text>";
    let mut s = Shown::open(&view(body), W, 600.);
    assert!(s.codes().is_empty(), "{:?}", s.codes());
    let (c, after) = (s.bounds("Text", 0), s.bounds("Text", 1));
    assert!(
        f(after.top()) - f(c.bottom()) < 40.,
        "the column is as tall as its text"
    );
}

fn a_class_given_twice_takes_the_last_value() {
    let body =
        "<Row class=\"gap-2 gap-4\"><Text><Link>A</Link></Text><Text><Link>B</Link></Text></Row>";
    let mut s = Shown::open(&view(body), W, 300.);
    let (a, b) = (s.bounds("Text", 0), s.bounds("Text", 1));
    assert!(
        (f(b.left()) - f(a.right()) - 16.).abs() <= 1.,
        "the gap is 16 px"
    );
    assert!(s.codes().is_empty(), "{:?}", s.codes());
}

fn main() {
    run(
        "overflow_rules",
        &[
            (
                "a_row_wider_than_the_pane_never_draws_outside_it",
                a_row_wider_than_the_pane_never_draws_outside_it,
            ),
            (
                "a_shrink_0_box_keeps_its_width",
                a_shrink_0_box_keeps_its_width,
            ),
            (
                "a_long_unbroken_text_does_not_push_the_button_out",
                a_long_unbroken_text_does_not_push_the_button_out,
            ),
            (
                "a_wrapping_row_keeps_its_items_whole",
                a_wrapping_row_keeps_its_items_whole,
            ),
            (
                "h_full_with_no_fixed_parent_is_its_content_height",
                h_full_with_no_fixed_parent_is_its_content_height,
            ),
            (
                "a_class_given_twice_takes_the_last_value",
                a_class_given_twice_takes_the_last_value,
            ),
        ],
    );
}
