// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! `random`, `randomInt` and `shuffle` draw from the scope, never from a generator of their own.

use std::cell::Cell;

use views_expr::{Limits, RANDOM, Scope, Value, eval_str};

/// A scope whose draws step through a fixed list, over and over.
struct Draws {
    seq: Vec<f64>,
    at: Cell<usize>,
}

impl Scope for Draws {
    fn lookup(&self, name: &str) -> Option<Value> {
        (name == RANDOM).then(|| {
            let i = self.at.get();
            self.at.set(i + 1);
            Value::Num(self.seq[i % self.seq.len()])
        })
    }
}

fn draws(seq: &[f64]) -> Draws {
    Draws {
        seq: seq.to_vec(),
        at: Cell::new(0),
    }
}

fn eval(src: &str, s: &dyn Scope) -> Result<Value, String> {
    eval_str(src, s, Limits::default())
}

#[test]
fn random_is_the_next_draw() {
    let s = draws(&[0.25, 0.5]);
    assert_eq!(eval("random()", &s), Ok(Value::Num(0.25)));
    assert_eq!(eval("random()", &s), Ok(Value::Num(0.5)));
}

#[test]
fn random_int_covers_both_ends() {
    assert_eq!(eval("randomInt(1, 6)", &draws(&[0.0])), Ok(Value::Num(1.0)));
    assert_eq!(
        eval("randomInt(1, 6)", &draws(&[0.999])),
        Ok(Value::Num(6.0))
    );
    assert_eq!(eval("randomInt(6, 1)", &draws(&[0.5])), Ok(Value::Num(4.0)));
    assert!(eval("randomInt(\"a\", 2)", &draws(&[0.5])).is_err());
}

#[test]
fn shuffle_keeps_every_item() {
    let v = eval("shuffle([1, 2, 3, 4])", &draws(&[0.1, 0.9, 0.4])).unwrap();
    let Value::List(l) = v else { panic!() };
    let mut got: Vec<f64> = l.iter().map(|x| x.as_num().unwrap()).collect();
    got.sort_by(f64::total_cmp);
    assert_eq!(got, vec![1.0, 2.0, 3.0, 4.0]);
    assert_eq!(eval("shuffle([])", &draws(&[0.5])), Ok(Value::list(vec![])));
}

#[test]
fn without_a_generator_they_fail() {
    let e = eval("random()", &views_expr::Empty).unwrap_err();
    assert!(e.contains("only works in an action"), "{e}");
    assert!(eval("randomInt(1, 2)", &views_expr::Empty).is_err());
    assert!(eval("random(1)", &draws(&[0.5])).is_err());
}

#[test]
fn a_draw_out_of_range_is_refused() {
    assert!(eval("random()", &draws(&[1.0])).is_err());
}
