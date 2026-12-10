// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Expression syntax tree and parser.

use crate::{
    ParseError, Value,
    lexer::{Tok, Token, lex},
};

/// Deepest nesting the parser accepts. Keeps hostile input off the stack.
pub const MAX_DEPTH: usize = 48;

/// Tallest expression tree the parser builds. Unlike [`MAX_DEPTH`] this counts every operator
/// in a chain such as `1 + 1 + 1` or `a.b.c`, which the parser reads in a loop but evaluation
/// walks one level at a time. Keeps evaluation, dependency walks and dropping a tree off the
/// stack.
pub const MAX_HEIGHT: usize = 128;

/// A parsed expression with the height of its tree.
type Parsed = Result<(Expr, usize), ParseError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnOp {
    Not,
    Neg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Coalesce,
}

/// A parsed expression. More forms may be added, so a `match` needs a `_` arm.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Expr {
    Lit(Value),
    Var(String),
    Member(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Cond(Box<Expr>, Box<Expr>, Box<Expr>),
    List(Vec<Expr>),
    Record(Vec<(String, Expr)>),
    Lambda(Vec<String>, Box<Expr>),
}

impl Expr {
    /// The static path this expression names (`shared.items.0`), if it is one.
    pub fn as_path(&self) -> Option<Vec<String>> {
        match self {
            Expr::Var(v) => Some(vec![v.clone()]),
            Expr::Member(b, f) => {
                let mut p = b.as_path()?;
                p.push(f.clone());
                Some(p)
            }
            Expr::Index(b, i) => {
                let mut p = b.as_path()?;
                match &**i {
                    Expr::Lit(Value::Num(n)) if *n >= 0.0 && n.fract() == 0.0 => {
                        p.push((*n as usize).to_string())
                    }
                    Expr::Lit(Value::Str(s)) => p.push(s.to_string()),
                    _ => return None,
                }
                Some(p)
            }
            _ => None,
        }
    }
}

/// Parse one expression.
pub fn parse(src: &str) -> Result<Expr, ParseError> {
    let mut p = Parser {
        toks: lex(src)?,
        pos: 0,
        depth: 0,
    };
    let (e, _) = p.expr()?;
    p.expect_eof()?;
    Ok(e)
}

/// Parse a `;`-separated sequence of expressions (an action list).
pub fn parse_seq(src: &str) -> Result<Vec<Expr>, ParseError> {
    let mut p = Parser {
        toks: lex(src)?,
        pos: 0,
        depth: 0,
    };
    let mut out = Vec::new();
    loop {
        while p.eat(";") {}
        if p.peek() == &Tok::Eof {
            break;
        }
        out.push(p.expr()?.0);
        if !p.eat(";") {
            p.expect_eof()?;
            break;
        }
    }
    Ok(out)
}

struct Parser {
    toks: Vec<Token>,
    pos: usize,
    depth: usize,
}

impl Parser {
    fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }

    fn peek_at(&self, n: usize) -> &Tok {
        &self.toks[(self.pos + n).min(self.toks.len() - 1)].tok
    }

    fn offset(&self) -> usize {
        self.toks[self.pos].start
    }

    fn bump(&mut self) -> Tok {
        let t = self.toks[self.pos].tok.clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }

    fn eat(&mut self, p: &str) -> bool {
        if matches!(self.peek(), Tok::Punct(q) if *q == p) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn err(&self, msg: impl Into<String>) -> ParseError {
        // A `!` as the last token may be the first half of `!=`.
        let cut_ne = self.peek() == &Tok::Punct("!") && self.peek_at(1) == &Tok::Eof;
        if self.peek() == &Tok::Eof || cut_ne {
            ParseError::incomplete(msg, self.offset())
        } else {
            ParseError::new(msg, self.offset())
        }
    }

    fn expect(&mut self, p: &str) -> Result<(), ParseError> {
        if self.eat(p) {
            Ok(())
        } else {
            Err(self.err(format!("expected '{p}'")))
        }
    }

    fn expect_eof(&self) -> Result<(), ParseError> {
        if self.peek() == &Tok::Eof {
            Ok(())
        } else {
            Err(self.err("unexpected input after expression"))
        }
    }

    fn ident(&mut self) -> Result<String, ParseError> {
        match self.peek().clone() {
            Tok::Ident(s) => {
                self.bump();
                Ok(s)
            }
            _ => Err(self.err("expected a name")),
        }
    }

    /// Check the height of a node about to be built.
    fn node(&self, e: Expr, height: usize) -> Parsed {
        if height > MAX_HEIGHT {
            return Err(ParseError::new(
                "expression nested too deeply",
                self.offset(),
            ));
        }
        Ok((e, height))
    }

    fn expr(&mut self) -> Parsed {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(ParseError::new(
                "expression nested too deeply",
                self.offset(),
            ));
        }
        let r = self.lambda_or_cond();
        self.depth -= 1;
        r
    }

    fn lambda_or_cond(&mut self) -> Parsed {
        if let (Tok::Ident(name), Tok::Punct("=>")) = (self.peek().clone(), self.peek_at(1)) {
            self.bump();
            self.bump();
            let (body, h) = self.expr()?;
            return self.node(Expr::Lambda(vec![name], Box::new(body)), h + 1);
        }
        if self.peek() == &Tok::Punct("(") && self.is_paren_lambda() {
            self.bump();
            let mut params = Vec::new();
            while !self.eat(")") {
                params.push(self.ident()?);
                if !self.eat(",") {
                    self.expect(")")?;
                    break;
                }
            }
            self.expect("=>")?;
            let (body, h) = self.expr()?;
            return self.node(Expr::Lambda(params, Box::new(body)), h + 1);
        }
        let (c, hc) = self.binary(0)?;
        if self.eat("?") {
            let (a, ha) = self.expr()?;
            self.expect(":")?;
            let (b, hb) = self.expr()?;
            let h = 1 + hc.max(ha).max(hb);
            return self.node(Expr::Cond(Box::new(c), Box::new(a), Box::new(b)), h);
        }
        Ok((c, hc))
    }

    fn is_paren_lambda(&self) -> bool {
        // `(a, b` and `(a, b)` at the end of the input can only start a lambda, so the
        // error they give is "incomplete"; `(a)` alone stays a value in brackets.
        let mut i = 1;
        let mut comma = false;
        loop {
            match self.peek_at(i) {
                Tok::Ident(_) => i += 1,
                Tok::Punct(",") => {
                    comma = true;
                    i += 1;
                }
                Tok::Punct(")") => {
                    return match self.peek_at(i + 1) {
                        Tok::Punct("=>") => true,
                        Tok::Eof => comma || i == 1,
                        _ => false,
                    };
                }
                Tok::Eof => return comma,
                _ => return false,
            }
        }
    }

    fn binary(&mut self, min_prec: u8) -> Parsed {
        let (mut lhs, mut hl) = self.unary()?;
        while let Tok::Punct(p) = self.peek() {
            let Some((op, prec)) = binop(p) else { break };
            if prec < min_prec {
                break;
            }
            self.bump();
            self.depth += 1;
            if self.depth > MAX_DEPTH {
                return Err(ParseError::new(
                    "expression nested too deeply",
                    self.offset(),
                ));
            }
            let rhs = self.binary(prec + 1);
            self.depth -= 1;
            let (rhs, hr) = rhs?;
            (lhs, hl) = self.node(
                Expr::Binary(op, Box::new(lhs), Box::new(rhs)),
                1 + hl.max(hr),
            )?;
        }
        Ok((lhs, hl))
    }

    fn unary(&mut self) -> Parsed {
        let op = if self.eat("!") {
            UnOp::Not
        } else if self.eat("-") {
            UnOp::Neg
        } else {
            return self.postfix();
        };
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(ParseError::new(
                "expression nested too deeply",
                self.offset(),
            ));
        }
        let e = self.unary();
        self.depth -= 1;
        let (e, h) = e?;
        self.node(Expr::Unary(op, Box::new(e)), h + 1)
    }

    fn postfix(&mut self) -> Parsed {
        let (mut e, mut h) = self.primary()?;
        loop {
            if self.eat(".") {
                let field = self.ident()?;
                (e, h) = self.node(Expr::Member(Box::new(e), field), h + 1)?;
            } else if self.eat("[") {
                let (i, hi) = self.expr()?;
                self.expect("]")?;
                (e, h) = self.node(Expr::Index(Box::new(e), Box::new(i)), 1 + h.max(hi))?;
            } else if self.peek() == &Tok::Punct("(") {
                let Expr::Var(name) = e else {
                    return Err(self.err("only named functions can be called"));
                };
                self.bump();
                let (args, ha) = self.list_items(")")?;
                (e, h) = self.node(Expr::Call(name, args), 1 + ha)?;
            } else {
                return Ok((e, h));
            }
        }
    }

    /// Items up to `close`, with the height of the tallest.
    fn list_items(&mut self, close: &str) -> Result<(Vec<Expr>, usize), ParseError> {
        let mut items = Vec::new();
        let mut height = 0;
        while !self.eat(close) {
            let (item, h) = self.expr()?;
            items.push(item);
            height = height.max(h);
            if !self.eat(",") {
                self.expect(close)?;
                break;
            }
        }
        Ok((items, height))
    }

    fn primary(&mut self) -> Parsed {
        match self.peek().clone() {
            Tok::Num(n) => {
                self.bump();
                Ok((Expr::Lit(Value::Num(n)), 1))
            }
            Tok::Str(s) => {
                self.bump();
                Ok((Expr::Lit(Value::str(s)), 1))
            }
            Tok::Ident(s) => {
                self.bump();
                let e = match s.as_str() {
                    "true" => Expr::Lit(Value::Bool(true)),
                    "false" => Expr::Lit(Value::Bool(false)),
                    "null" => Expr::Lit(Value::Null),
                    _ => Expr::Var(s),
                };
                Ok((e, 1))
            }
            Tok::Punct("(") => {
                self.bump();
                let e = self.expr()?;
                self.expect(")")?;
                Ok(e)
            }
            Tok::Punct("[") => {
                self.bump();
                let (items, h) = self.list_items("]")?;
                self.node(Expr::List(items), 1 + h)
            }
            Tok::Punct("{") => {
                self.bump();
                let mut fields = Vec::new();
                let mut height = 0;
                while !self.eat("}") {
                    let key = match self.bump() {
                        Tok::Ident(s) | Tok::Str(s) => s,
                        Tok::Eof => {
                            return Err(ParseError::incomplete("expected '}'", self.offset()));
                        }
                        _ => return Err(ParseError::new("expected a field name", self.offset())),
                    };
                    self.expect(":")?;
                    let (value, h) = self.expr()?;
                    height = height.max(h);
                    fields.push((key, value));
                    if !self.eat(",") {
                        self.expect("}")?;
                        break;
                    }
                }
                self.node(Expr::Record(fields), 1 + height)
            }
            Tok::Eof => Err(self.err("expected an expression")),
            other => Err(self.err(format!("unexpected {}", describe(&other)))),
        }
    }
}

fn describe(t: &Tok) -> String {
    match t {
        Tok::Punct(p) => format!("'{p}'"),
        Tok::Num(_) => "number".into(),
        Tok::Str(_) => "text".into(),
        Tok::Ident(s) => format!("'{s}'"),
        Tok::Eof => "end".into(),
    }
}

fn binop(p: &str) -> Option<(BinOp, u8)> {
    Some(match p {
        "??" => (BinOp::Coalesce, 1),
        "||" => (BinOp::Or, 2),
        "&&" => (BinOp::And, 3),
        "==" => (BinOp::Eq, 4),
        "!=" => (BinOp::Ne, 4),
        "<" => (BinOp::Lt, 5),
        "<=" => (BinOp::Le, 5),
        ">" => (BinOp::Gt, 5),
        ">=" => (BinOp::Ge, 5),
        "+" => (BinOp::Add, 6),
        "-" => (BinOp::Sub, 6),
        "*" => (BinOp::Mul, 7),
        "/" => (BinOp::Div, 7),
        "%" => (BinOp::Rem, 7),
        _ => return None,
    })
}
