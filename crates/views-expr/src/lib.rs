// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Isonomic Views formula language.
//!
//! Expressions are pure and total: no side effects, no I/O, no unbounded loops, and every
//! evaluation runs under a step limit. This crate depends on no other Views crate so it can
//! move to its own repository when the data grid needs it.

mod arity;
mod bounded;
mod date;
mod deps;
mod equal;
mod eval;
mod format;
mod formats;
mod functions;
mod instant;
mod lexer;
mod locale;
mod numbers;
mod parser;
mod pattern;
mod random;
mod rename;
mod stdlib;
mod text;
mod time;
mod value;

use std::fmt;

pub use date::{
    format as format_date, from_civil, iso as iso_date, month_text, parse_iso as parse_date,
    parse_month, to_civil,
};
pub use deps::deps;
pub use eval::{
    Empty, ErrorKind, EvalError, EvalResult, Evaluator, Limits, Scope, compare, evaluate,
};
pub use format::{compact, currency, grouped, percent};
pub use functions::FUNCTIONS;
pub use locale::{LOCALE, Locale, MISSING, Plural, minor_units};
pub use parser::{BinOp, Expr, MAX_DEPTH, MAX_HEIGHT, UnOp, parse, parse_seq};
pub use random::RANDOM;
pub use rename::rename_free;
pub use stdlib::is_email;
pub use time::{CLOCK, clock_value, clock_value_in, parse_clock, parse_stamp, stamp};
pub use value::{Value, fmt_num};

/// A syntax error, with the byte offset where it was found.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParseError {
    pub message: String,
    pub offset: usize,
    /// True when the input simply ended too early. A streaming caller holds such an
    /// expression back instead of reporting it.
    pub incomplete: bool,
}

impl ParseError {
    pub fn new(message: impl Into<String>, offset: usize) -> Self {
        ParseError {
            message: message.into(),
            offset,
            incomplete: false,
        }
    }

    pub fn incomplete(message: impl Into<String>, offset: usize) -> Self {
        ParseError {
            message: message.into(),
            offset,
            incomplete: true,
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.message, self.offset)
    }
}

impl std::error::Error for ParseError {}

/// Parse and evaluate in one step.
pub fn eval_str(src: &str, scope: &dyn Scope, limits: Limits) -> Result<Value, String> {
    let e = parse(src).map_err(|e| e.to_string())?;
    evaluate(&e, scope, limits).map_err(|e| e.to_string())
}
