// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Attributes of an opening tag.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use super::Scanner;
use crate::lex::{Brace, decode_entities, is_attr_byte, line_ends, match_brace, wrong_end};
use crate::{Attr, AttrValue, Severity, Span};

/// The attributes of one tag as they are read. A name read again replaces the earlier
/// attribute, which then counts as read last. Each attribute costs constant time on average,
/// so a tag with very many attributes is still read in linear time.
#[derive(Default)]
pub(crate) struct Attrs {
    /// In reading order; `None` where a later attribute replaced this one.
    slots: Vec<Option<Attr>>,
    at: HashMap<Name, usize>,
}

impl Attrs {
    /// Add `a`; true when it replaces an earlier attribute of the same name.
    pub fn push(&mut self, a: Attr) -> bool {
        let i = self.slots.len();
        let earlier = self.at.insert(Name(a.name.clone()), i);
        if let Some(e) = earlier {
            self.slots[e] = None;
        }
        self.slots.push(Some(a));
        earlier.is_some()
    }

    pub fn into_vec(self) -> Vec<Attr> {
        self.slots.into_iter().flatten().collect()
    }
}

/// An attribute name as a map key. Tests count how often two names are compared.
#[derive(Eq)]
struct Name(String);

impl PartialEq for Name {
    fn eq(&self, other: &Name) -> bool {
        #[cfg(test)]
        tests::COMPARED.with(|c| c.set(c.get() + 1));
        self.0 == other.0
    }
}

impl Hash for Name {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.0.hash(h);
    }
}

impl Scanner<'_> {
    /// Ok(None): attribute skipped with a diagnostic. Err: input ended mid-attribute.
    pub(super) fn attr(&mut self) -> Result<Option<Attr>, ()> {
        let start = self.st.i;
        while self.st.i < self.b.len() && is_attr_byte(self.b[self.st.i]) {
            self.st.i += 1;
        }
        let name = self.src[start..self.st.i].to_string();
        self.skip_ws();
        if self.st.i >= self.b.len() {
            return Err(());
        }
        if self.b[self.st.i] != b'=' {
            let end = start + name.len();
            return Ok(Some(Attr {
                name,
                value: AttrValue::Flag,
                span: Span::new(start, end),
            }));
        }
        self.st.i += 1;
        self.value(name, start)
    }

    /// A value with no name before its `=` (at `self.st.i`): read the value as one unit and
    /// report it once as `bad-attribute`. Err: input ended inside it.
    pub(super) fn nameless(&mut self) -> Result<(), ()> {
        let start = self.st.i;
        let before = self.st.diags.len();
        self.st.i += 1;
        let r = self.value(String::new(), start);
        self.st.diags.truncate(before);
        r?;
        self.diag(
            "bad-attribute",
            Severity::Error,
            "a value needs a name before '='",
            start,
            self.st.i,
        );
        Ok(())
    }

    /// The value after `name=`; `start` is where the attribute began.
    fn value(&mut self, name: String, start: usize) -> Result<Option<Attr>, ()> {
        self.skip_ws();
        if self.st.i >= self.b.len() {
            return Err(());
        }
        match self.b[self.st.i] {
            q @ (b'"' | b'\'') => {
                let vs = self.st.i + 1;
                match self.b[vs..].iter().position(|&c| c == q) {
                    Some(len) => {
                        self.st.i = vs + len + 1;
                        let v = line_ends(decode_entities(&self.src[vs..vs + len]));
                        Ok(Some(Attr {
                            name,
                            value: AttrValue::Str(v),
                            span: Span::new(start, self.st.i),
                        }))
                    }
                    None => Err(()),
                }
            }
            b'{' => match match_brace(self.b, self.st.i) {
                Brace::Closed(end) => {
                    let s = self.st.i;
                    let v = self.src[s + 1..end].to_string();
                    self.st.i = end + 1;
                    if v.trim().is_empty() {
                        self.diag(
                            "empty-expression",
                            Severity::Warning,
                            format!("empty {{}} for '{name}'; the attribute is left out"),
                            s,
                            self.st.i,
                        );
                        return Ok(None);
                    }
                    Ok(Some(Attr {
                        name,
                        value: AttrValue::Expr(v),
                        span: Span::new(start, self.st.i),
                    }))
                }
                Brace::Wrong(w) => {
                    let s = self.st.i;
                    let end = wrong_end(self.b, w).ok_or(())?;
                    self.st.i = end;
                    self.wrong_bracket(s, w, end);
                    Ok(None)
                }
                Brace::Open => Err(()),
            },
            _ => {
                let s = self.st.i;
                // The value ends at whitespace, `>` or the `/>` that closes the tag; a `/`
                // inside it (a path or URL) is part of the value.
                while self.st.i < self.b.len()
                    && !self.b[self.st.i].is_ascii_whitespace()
                    && self.b[self.st.i] != b'>'
                {
                    if self.b[self.st.i] == b'/' {
                        match self.b.get(self.st.i + 1) {
                            Some(b'>') => break,
                            None => return Err(()),
                            _ => {}
                        }
                    }
                    self.st.i += 1;
                }
                if self.st.i >= self.b.len() {
                    return Err(());
                }
                self.diag(
                    "unquoted-value",
                    Severity::Error,
                    format!("value of '{name}' needs quotes or braces"),
                    s,
                    self.st.i,
                );
                Ok(None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    thread_local! {
        pub static COMPARED: Cell<usize> = const { Cell::new(0) };
    }

    /// Name comparisons made while parsing `src`.
    fn compared(src: &str) -> usize {
        COMPARED.with(|c| c.set(0));
        crate::parse(src);
        COMPARED.with(Cell::get)
    }

    fn tag(n: usize, dup: bool) -> String {
        let mut s = String::from("<A");
        for i in 0..n {
            s.push_str(&format!(" a{i}=\"1\""));
            if dup {
                s.push_str(&format!(" a{i}=\"2\""));
            }
        }
        s + "/>"
    }

    #[test]
    fn attribute_names_are_compared_a_linear_number_of_times() {
        for dup in [false, true] {
            for n in [1_000, 10_000, 40_000] {
                let c = compared(&tag(n, dup));
                // Comparing every attribute with every earlier one would be n * n / 2.
                assert!(
                    c <= 2 * n,
                    "{n} attributes (duplicates: {dup}): {c} comparisons"
                );
            }
        }
    }

    #[test]
    fn a_name_read_again_replaces_the_earlier_one_and_moves_last() {
        let d = crate::parse(r#"<A x="1" y="2" x="3" z/>"#);
        let crate::Node::Element(e) = &d.nodes[0] else {
            panic!("{:?}", d.nodes)
        };
        let got: Vec<(&str, &crate::AttrValue)> = e
            .attrs
            .iter()
            .map(|a| (a.name.as_str(), &a.value))
            .collect();
        use crate::AttrValue::{Flag, Str};
        assert_eq!(
            got,
            [
                ("y", &Str("2".into())),
                ("x", &Str("3".into())),
                ("z", &Flag)
            ]
        );
        assert_eq!(d.diagnostics.len(), 1, "{:?}", d.diagnostics);
        assert_eq!(d.diagnostics[0].code, "duplicate-attribute");
        assert_eq!(d.diagnostics[0].span, crate::Span::new(15, 20));
    }
}
