//! The `.mm` parametric modeling language: lexer, recursive-descent parser,
//! AST and evaluator.
//!
//! Example:
//! ```text
//! bracket = box(40, 30, 4)
//!     .sub(cylinder(3, 10).translate(10, 10, 0))
//!     .sub(cylinder(3, 10).translate(30, 10, 0));
//! export(bracket, "bracket.stl");
//! print(volume(bracket));
//! ```

use crate::csg;
use crate::io::{export_obj, export_stl_ascii, export_stl_binary, import_stl};
use crate::json::{fmt_number, Json};
use crate::mesh::{Mesh, Metrics};
use crate::primitives::{
    make_box, make_cone, make_cylinder, make_extrude, make_revolve, make_sphere, make_torus,
    make_wedge,
};
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct DslError {
    /// 1-based source line; 0 for errors without a source location (I/O).
    pub line: usize,
    /// 1-based source column.
    pub col: usize,
    pub message: String,
}

impl DslError {
    pub fn new(line: usize, col: usize, message: impl Into<String>) -> Self {
        DslError {
            line,
            col,
            message: message.into(),
        }
    }
}

impl fmt::Display for DslError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "{}", self.message)
        } else {
            write!(f, "line {}, col {}: {}", self.line, self.col, self.message)
        }
    }
}

impl std::error::Error for DslError {}

// ---------------------------------------------------------------------------
// Lexer
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Dot,
    Semi,
    Eq,
    Eof,
}

impl Tok {
    fn describe(&self) -> String {
        match self {
            Tok::Num(_) => "number".into(),
            Tok::Str(_) => "string".into(),
            Tok::Ident(s) => format!("identifier '{s}'"),
            Tok::Plus => "'+'".into(),
            Tok::Minus => "'-'".into(),
            Tok::Star => "'*'".into(),
            Tok::Slash => "'/'".into(),
            Tok::Percent => "'%'".into(),
            Tok::LParen => "'('".into(),
            Tok::RParen => "')'".into(),
            Tok::LBracket => "'['".into(),
            Tok::RBracket => "']'".into(),
            Tok::Comma => "','".into(),
            Tok::Dot => "'.'".into(),
            Tok::Semi => "';'".into(),
            Tok::Eq => "'='".into(),
            Tok::Eof => "end of input".into(),
        }
    }
}

#[derive(Clone, Debug)]
struct Token {
    kind: Tok,
    line: usize,
    col: usize,
}

struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    fn new(src: &str) -> Self {
        // Accept UTF-8 files saved with a byte-order mark (PowerShell 5.1's
        // `-Encoding UTF8`, many Windows editors): U+FEFF at the very start is
        // not part of the program.
        let src = src.strip_prefix('\u{feff}').unwrap_or(src);
        Lexer {
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, n: usize) -> Option<char> {
        self.chars.get(self.pos + n).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn skip_ws_and_comments(&mut self) -> Result<(), DslError> {
        loop {
            match self.peek() {
                Some(c) if c.is_whitespace() => {
                    self.bump();
                }
                Some('/') if self.peek_at(1) == Some('/') => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                Some('#') => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                Some('/') if self.peek_at(1) == Some('*') => {
                    let start_line = self.line;
                    let start_col = self.col;
                    self.bump();
                    self.bump();
                    let mut depth = 1usize;
                    while depth > 0 {
                        let Some(c) = self.bump() else {
                            return Err(DslError::new(
                                start_line,
                                start_col,
                                "unterminated block comment",
                            ));
                        };
                        if c == '/' && self.peek() == Some('*') {
                            self.bump();
                            depth += 1;
                        } else if c == '*' && self.peek() == Some('/') {
                            self.bump();
                            depth -= 1;
                        }
                    }
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn tokenize(mut self) -> Result<Vec<Token>, DslError> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token()?;
            let is_eof = matches!(token.kind, Tok::Eof);
            tokens.push(token);
            if is_eof {
                break;
            }
        }
        Ok(tokens)
    }

    fn next_token(&mut self) -> Result<Token, DslError> {
        self.skip_ws_and_comments()?;
        let line = self.line;
        let col = self.col;
        let Some(c) = self.bump() else {
            return Ok(Token {
                kind: Tok::Eof,
                line,
                col,
            });
        };
        let kind = match c {
            '+' => Tok::Plus,
            '-' => Tok::Minus,
            '*' => Tok::Star,
            '/' => Tok::Slash,
            '%' => Tok::Percent,
            '(' => Tok::LParen,
            ')' => Tok::RParen,
            '[' => Tok::LBracket,
            ']' => Tok::RBracket,
            ',' => Tok::Comma,
            '.' => {
                if matches!(self.peek(), Some(d) if d.is_ascii_digit()) {
                    self.lex_number(Some('.'), line, col)?
                } else {
                    Tok::Dot
                }
            }
            ';' => Tok::Semi,
            '=' => Tok::Eq,
            '"' => Tok::Str(self.lex_string(line, col)?),
            '0'..='9' => self.lex_number(Some(c), line, col)?,
            _ if c.is_ascii_alphabetic() || c == '_' => {
                let mut s = String::new();
                s.push(c);
                while let Some(n) = self.peek() {
                    if n.is_ascii_alphanumeric() || n == '_' {
                        s.push(n);
                        self.bump();
                    } else {
                        break;
                    }
                }
                Tok::Ident(s)
            }
            other => {
                return Err(DslError::new(
                    line,
                    col,
                    format!("unexpected character '{other}'"),
                ));
            }
        };
        Ok(Token { kind, line, col })
    }

    fn lex_number(
        &mut self,
        first: Option<char>,
        line: usize,
        col: usize,
    ) -> Result<Tok, DslError> {
        let mut s = String::new();
        if let Some(c) = first {
            s.push(c);
        }
        if first == Some('.') {
            while matches!(self.peek(), Some(d) if d.is_ascii_digit()) {
                s.push(self.bump().unwrap());
            }
        } else {
            while matches!(self.peek(), Some(d) if d.is_ascii_digit()) {
                s.push(self.bump().unwrap());
            }
            if self.peek() == Some('.') && matches!(self.peek_at(1), Some(d) if d.is_ascii_digit())
            {
                s.push(self.bump().unwrap());
                while matches!(self.peek(), Some(d) if d.is_ascii_digit()) {
                    s.push(self.bump().unwrap());
                }
            }
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            let mut k = 1usize;
            if matches!(self.peek_at(k), Some('+' | '-')) {
                k += 1;
            }
            if matches!(self.peek_at(k), Some(d) if d.is_ascii_digit()) {
                s.push(self.bump().unwrap()); // e / E
                if matches!(self.peek(), Some('+' | '-')) {
                    s.push(self.bump().unwrap());
                }
                while matches!(self.peek(), Some(d) if d.is_ascii_digit()) {
                    s.push(self.bump().unwrap());
                }
            }
        }
        let value: f64 = s
            .parse()
            .map_err(|_| DslError::new(line, col, format!("invalid number '{s}'")))?;
        if !value.is_finite() {
            return Err(DslError::new(
                line,
                col,
                format!("number out of range '{s}'"),
            ));
        }
        Ok(Tok::Num(value))
    }

    fn lex_string(&mut self, line: usize, col: usize) -> Result<String, DslError> {
        let mut out = String::new();
        loop {
            let Some(c) = self.bump() else {
                return Err(DslError::new(line, col, "unterminated string literal"));
            };
            match c {
                '"' => return Ok(out),
                '\n' | '\r' => {
                    return Err(DslError::new(
                        line,
                        col,
                        "unterminated string literal (newline inside string)",
                    ));
                }
                '\\' => {
                    let Some(esc) = self.bump() else {
                        return Err(DslError::new(line, col, "unterminated string escape"));
                    };
                    match esc {
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'r' => out.push('\r'),
                        '\\' => out.push('\\'),
                        '"' => out.push('"'),
                        '\'' => out.push('\''),
                        '/' => out.push('/'),
                        '0' => out.push('\0'),
                        'u' => {
                            let hi = self.lex_hex4(line, col)?;
                            let code = if (0xD800..=0xDBFF).contains(&hi) {
                                // UTF-16 surrogate pair: high surrogate followed by `\u` + low surrogate.
                                if self.bump() != Some('\\') || self.bump() != Some('u') {
                                    return Err(DslError::new(
                                        line,
                                        col,
                                        "unpaired high surrogate in \\u escape",
                                    ));
                                }
                                let lo = self.lex_hex4(line, col)?;
                                if !(0xDC00..=0xDFFF).contains(&lo) {
                                    return Err(DslError::new(
                                        line,
                                        col,
                                        "invalid low surrogate in \\u escape",
                                    ));
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else if (0xDC00..=0xDFFF).contains(&hi) {
                                return Err(DslError::new(
                                    line,
                                    col,
                                    "unpaired low surrogate in \\u escape",
                                ));
                            } else {
                                hi
                            };
                            let Some(ch) = char::from_u32(code) else {
                                return Err(DslError::new(
                                    line,
                                    col,
                                    "invalid unicode scalar in \\u escape",
                                ));
                            };
                            out.push(ch);
                        }
                        other => {
                            return Err(DslError::new(
                                self.line,
                                self.col,
                                format!("unknown escape sequence '\\{other}'"),
                            ));
                        }
                    }
                }
                c => out.push(c),
            }
        }
    }

    fn lex_hex4(&mut self, line: usize, col: usize) -> Result<u32, DslError> {
        let mut code = 0u32;
        for _ in 0..4 {
            let Some(h) = self.bump() else {
                return Err(DslError::new(line, col, "truncated \\u escape in string"));
            };
            let Some(d) = h.to_digit(16) else {
                return Err(DslError::new(
                    self.line,
                    self.col,
                    "invalid hex digit in \\u escape",
                ));
            };
            code = code * 16 + d;
        }
        Ok(code)
    }
}

// ---------------------------------------------------------------------------
// AST and parser
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Pos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

impl BinOp {
    pub fn symbol(&self) -> &'static str {
        match self {
            BinOp::Add => "+",
            BinOp::Sub => "-",
            BinOp::Mul => "*",
            BinOp::Div => "/",
            BinOp::Rem => "%",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub line: usize,
    pub col: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    Num(f64),
    Str(String),
    Bool(bool),
    Var(String),
    List(Vec<Expr>),
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    Method {
        receiver: Box<Expr>,
        name: String,
        args: Vec<Expr>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Assign { name: String, expr: Expr },
    Expr(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub statements: Vec<Stmt>,
}

/// Parse a complete `.mm` program. Statements are separated by semicolons;
/// the trailing semicolon after the final statement is optional.
pub fn parse_program(source: &str) -> Result<Program, DslError> {
    let tokens = Lexer::new(source).tokenize()?;
    Parser {
        tokens,
        pos: 0,
        depth: 0,
    }
    .parse_program()
}

/// Maximum nesting depth of expressions (parentheses, list/call arguments and
/// unary operators). The parser and evaluator are recursive, so unbounded
/// nesting would otherwise overflow the call stack and abort the process.
const MAX_EXPR_DEPTH: usize = 128;

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    depth: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        let idx = self.pos.min(self.tokens.len().saturating_sub(1));
        &self.tokens[idx]
    }

    fn peek_next(&self) -> &Token {
        let idx = (self.pos + 1).min(self.tokens.len().saturating_sub(1));
        &self.tokens[idx]
    }

    fn advance(&mut self) -> Token {
        let idx = self.pos.min(self.tokens.len().saturating_sub(1));
        let tok = self.tokens[idx].clone();
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn err(tok: &Token, msg: impl Into<String>) -> DslError {
        DslError::new(tok.line, tok.col, msg)
    }

    fn parse_program(mut self) -> Result<Program, DslError> {
        let mut statements = Vec::new();
        loop {
            while matches!(self.peek().kind, Tok::Semi) {
                self.advance();
            }
            if matches!(self.peek().kind, Tok::Eof) {
                break;
            }
            let stmt = self.parse_statement()?;
            statements.push(stmt);
            if matches!(self.peek().kind, Tok::Semi) {
                self.advance();
            } else if matches!(self.peek().kind, Tok::Eof) {
                break;
            } else {
                let tok = self.peek().clone();
                return Err(Self::err(
                    &tok,
                    format!(
                        "expected ';' after statement, found {}",
                        tok.kind.describe()
                    ),
                ));
            }
        }
        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<Stmt, DslError> {
        if let Tok::Ident(name) = self.peek().kind.clone() {
            if matches!(self.peek_next().kind, Tok::Eq) {
                self.advance(); // name
                self.advance(); // '='
                let expr = self.parse_expr()?;
                return Ok(Stmt::Assign { name, expr });
            }
        }
        Ok(Stmt::Expr(self.parse_expr()?))
    }

    fn parse_expr(&mut self) -> Result<Expr, DslError> {
        self.parse_additive()
    }

    fn parse_additive(&mut self) -> Result<Expr, DslError> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.peek().kind {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => break,
            };
            let tok = self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                line: tok.line,
                col: tok.col,
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, DslError> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek().kind {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::Percent => BinOp::Rem,
                _ => break,
            };
            let tok = self.advance();
            let right = self.parse_unary()?;
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                line: tok.line,
                col: tok.col,
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, DslError> {
        self.depth += 1;
        if self.depth > MAX_EXPR_DEPTH {
            return Err(Self::err(
                self.peek(),
                format!("expression nesting is too deep (limit {MAX_EXPR_DEPTH})"),
            ));
        }
        let result = self.parse_unary_inner();
        self.depth -= 1;
        result
    }

    fn parse_unary_inner(&mut self) -> Result<Expr, DslError> {
        match self.peek().kind {
            Tok::Minus | Tok::Plus => {
                let tok = self.advance();
                let op = if matches!(tok.kind, Tok::Minus) {
                    UnaryOp::Neg
                } else {
                    UnaryOp::Pos
                };
                let expr = self.parse_unary()?;
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op,
                        expr: Box::new(expr),
                    },
                    line: tok.line,
                    col: tok.col,
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, DslError> {
        let mut expr = self.parse_primary()?;
        while matches!(self.peek().kind, Tok::Dot) {
            self.advance(); // '.'
            let name_tok = self.advance();
            let name = match name_tok.kind {
                Tok::Ident(n) => n,
                _ => {
                    return Err(Self::err(
                        &name_tok,
                        format!(
                            "expected method name after '.', found {}",
                            name_tok.kind.describe()
                        ),
                    ));
                }
            };
            let lp = self.peek().clone();
            if !matches!(lp.kind, Tok::LParen) {
                return Err(Self::err(
                    &lp,
                    format!(
                        "expected '(' after method name, found {}",
                        lp.kind.describe()
                    ),
                ));
            }
            self.advance(); // '('
            let args = self.parse_args()?;
            expr = Expr {
                kind: ExprKind::Method {
                    receiver: Box::new(expr),
                    name,
                    args,
                },
                line: name_tok.line,
                col: name_tok.col,
            };
        }
        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, DslError> {
        let tok = self.peek().clone();
        match tok.kind.clone() {
            Tok::Num(n) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Num(n),
                    line: tok.line,
                    col: tok.col,
                })
            }
            Tok::Str(s) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::Str(s),
                    line: tok.line,
                    col: tok.col,
                })
            }
            Tok::Ident(name) => {
                self.advance();
                if matches!(self.peek().kind, Tok::LParen) {
                    self.advance(); // '('
                    let args = self.parse_args()?;
                    Ok(Expr {
                        kind: ExprKind::Call { name, args },
                        line: tok.line,
                        col: tok.col,
                    })
                } else if name == "true" {
                    Ok(Expr {
                        kind: ExprKind::Bool(true),
                        line: tok.line,
                        col: tok.col,
                    })
                } else if name == "false" {
                    Ok(Expr {
                        kind: ExprKind::Bool(false),
                        line: tok.line,
                        col: tok.col,
                    })
                } else {
                    Ok(Expr {
                        kind: ExprKind::Var(name),
                        line: tok.line,
                        col: tok.col,
                    })
                }
            }
            Tok::LParen => {
                self.advance();
                let expr = self.parse_expr()?;
                let close = self.peek().clone();
                if matches!(close.kind, Tok::RParen) {
                    self.advance();
                    Ok(expr)
                } else {
                    Err(Self::err(
                        &close,
                        format!("expected ')', found {}", close.kind.describe()),
                    ))
                }
            }
            Tok::LBracket => {
                self.advance();
                let mut items = Vec::new();
                if matches!(self.peek().kind, Tok::RBracket) {
                    self.advance();
                } else {
                    loop {
                        items.push(self.parse_expr()?);
                        let t = self.peek().clone();
                        match t.kind {
                            Tok::Comma => {
                                self.advance();
                                if matches!(self.peek().kind, Tok::RBracket) {
                                    self.advance();
                                    break;
                                }
                            }
                            Tok::RBracket => {
                                self.advance();
                                break;
                            }
                            _ => {
                                return Err(Self::err(
                                    &t,
                                    format!("expected ',' or ']', found {}", t.kind.describe()),
                                ));
                            }
                        }
                    }
                }
                Ok(Expr {
                    kind: ExprKind::List(items),
                    line: tok.line,
                    col: tok.col,
                })
            }
            Tok::Eof => Err(Self::err(
                &tok,
                "unexpected end of input; expected expression",
            )),
            other => Err(Self::err(
                &tok,
                format!("expected expression, found {}", other.describe()),
            )),
        }
    }

    /// Parse call arguments after the opening '(' has been consumed.
    fn parse_args(&mut self) -> Result<Vec<Expr>, DslError> {
        let mut args = Vec::new();
        if matches!(self.peek().kind, Tok::RParen) {
            self.advance();
            return Ok(args);
        }
        loop {
            args.push(self.parse_expr()?);
            let t = self.peek().clone();
            match t.kind {
                Tok::Comma => {
                    self.advance();
                    if matches!(self.peek().kind, Tok::RParen) {
                        self.advance();
                        break;
                    }
                }
                Tok::RParen => {
                    self.advance();
                    break;
                }
                _ => {
                    return Err(Self::err(
                        &t,
                        format!("expected ',' or ')', found {}", t.kind.describe()),
                    ));
                }
            }
        }
        Ok(args)
    }
}

// ---------------------------------------------------------------------------
// Runtime values
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
    Mesh(Mesh),
    List(Vec<Value>),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Nil => "nil",
            Value::Bool(_) => "boolean",
            Value::Num(_) => "number",
            Value::Str(_) => "string",
            Value::Mesh(_) => "mesh",
            Value::List(_) => "list",
        }
    }

    fn repr_string(&self) -> String {
        match self {
            Value::Nil => "nil".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => fmt_number(*n),
            Value::Str(s) => format!("{s:?}"),
            Value::Mesh(m) => m.metrics().to_json().to_string(),
            Value::List(items) => {
                let parts: Vec<String> = items.iter().map(|v| v.repr_string()).collect();
                format!("[{}]", parts.join(", "))
            }
        }
    }

    /// Text used by `print(...)` and the REPL/eval. Top-level strings print
    /// without quotes; meshes print as compact metrics JSON.
    pub fn display_string(&self) -> String {
        match self {
            Value::Str(s) => s.clone(),
            _ => self.repr_string(),
        }
    }

    pub fn type_summary(&self) -> String {
        match self {
            Value::Nil => "nil".into(),
            Value::Bool(b) => format!("boolean {b}"),
            Value::Num(n) => format!("number {}", fmt_number(*n)),
            Value::Str(s) => format!("string {s:?}"),
            Value::Mesh(m) => {
                let met = m.metrics();
                format!(
                    "mesh ({} triangles, volume {})",
                    met.triangles,
                    fmt_number(met.volume)
                )
            }
            Value::List(l) => format!("list ({} items)", l.len()),
        }
    }
}

/// One exported file recorded during a script run.
#[derive(Clone, Debug)]
pub struct ExportRecord {
    pub name: String,
    pub format: String,
    pub bytes: usize,
    pub metrics: Metrics,
}

impl ExportRecord {
    pub fn to_json(&self) -> Json {
        Json::obj(vec![
            ("name", Json::Str(self.name.clone())),
            ("format", Json::Str(self.format.clone())),
            ("bytes", Json::Num(self.bytes as f64)),
            ("metrics", self.metrics.to_json()),
        ])
    }
}

/// Result of one `Runner::run` call.
#[derive(Clone, Debug)]
pub struct RunResult {
    /// Value of the final statement (Nil for an empty program or print/export).
    pub value: Value,
    pub prints: Vec<String>,
    pub exports: Vec<ExportRecord>,
    /// Most recent mesh-valued expression evaluated during this run. This is
    /// what MCP tools use when a script has no explicit mesh result.
    pub last_mesh: Option<Mesh>,
}

// ---------------------------------------------------------------------------
// Evaluator
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum CsgOp {
    Union,
    Difference,
    Intersection,
}

#[derive(Clone, Copy)]
enum ExportKind {
    StlBinary,
    StlAscii,
    Obj,
}

impl ExportKind {
    fn name(&self) -> &'static str {
        match self {
            ExportKind::StlBinary => "stl-binary",
            ExportKind::StlAscii => "stl-ascii",
            ExportKind::Obj => "obj",
        }
    }
}

/// Stateful DSL interpreter. Variables persist between `run` calls (which is
/// what powers the REPL); prints and export records are per-run.
pub struct Runner {
    env: HashMap<String, Value>,
    base_dir: PathBuf,
    out_dir: PathBuf,
    prints: Vec<String>,
    exports: Vec<ExportRecord>,
    last_mesh: Option<Mesh>,
}

impl Runner {
    pub fn new(base_dir: impl Into<PathBuf>, out_dir: impl Into<PathBuf>) -> Self {
        Runner {
            env: HashMap::new(),
            base_dir: base_dir.into(),
            out_dir: out_dir.into(),
            prints: Vec::new(),
            exports: Vec::new(),
            last_mesh: None,
        }
    }

    pub fn out_dir(&self) -> &Path {
        &self.out_dir
    }

    pub fn set_out_dir(&mut self, dir: impl Into<PathBuf>) {
        self.out_dir = dir.into();
    }

    pub fn env_var(&self, name: &str) -> Option<&Value> {
        self.env.get(name)
    }

    /// Variable names (sorted) with short summaries, for the REPL `:vars`.
    pub fn variables(&self) -> Vec<(String, String)> {
        let mut names: Vec<&String> = self.env.keys().collect();
        names.sort();
        names
            .into_iter()
            .map(|k| (k.clone(), self.env[k].type_summary()))
            .collect()
    }

    /// Execute a program. Prints/exports/last_mesh reset at the start of each
    /// run; the variable environment persists.
    pub fn run(&mut self, source: &str) -> Result<RunResult, DslError> {
        self.prints.clear();
        self.exports.clear();
        self.last_mesh = None;
        let program = parse_program(source)?;
        let mut value = Value::Nil;
        for stmt in &program.statements {
            match stmt {
                Stmt::Assign { name, expr } => {
                    let v = self.eval_expr(expr)?;
                    self.env.insert(name.clone(), v.clone());
                    value = v;
                }
                Stmt::Expr(expr) => {
                    value = self.eval_expr(expr)?;
                }
            }
        }
        Ok(RunResult {
            value,
            prints: self.prints.clone(),
            exports: self.exports.clone(),
            last_mesh: self.last_mesh.clone(),
        })
    }

    pub fn run_file(&mut self, path: impl AsRef<Path>) -> Result<RunResult, DslError> {
        let path = path.as_ref();
        let source = fs::read_to_string(path)
            .map_err(|e| DslError::new(0, 0, format!("cannot read {}: {e}", path.display())))?;
        self.run(&source)
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, DslError> {
        let line = expr.line;
        let col = expr.col;
        let value =
            match &expr.kind {
                ExprKind::Num(n) => Value::Num(*n),
                ExprKind::Str(s) => Value::Str(s.clone()),
                ExprKind::Bool(b) => Value::Bool(*b),
                ExprKind::Var(name) => self.env.get(name).cloned().ok_or_else(|| {
                    DslError::new(line, col, format!("undefined variable '{name}'"))
                })?,
                ExprKind::List(items) => {
                    let mut vals = Vec::with_capacity(items.len());
                    for item in items {
                        vals.push(self.eval_expr(item)?);
                    }
                    Value::List(vals)
                }
                ExprKind::Unary { op, expr: inner } => {
                    let v = self.eval_expr(inner)?;
                    let what = match op {
                        UnaryOp::Neg => "unary '-'",
                        UnaryOp::Pos => "unary '+'",
                    };
                    let n = as_num(&v, what, line, col)?;
                    let r = match op {
                        UnaryOp::Neg => -n,
                        UnaryOp::Pos => n,
                    };
                    if !r.is_finite() {
                        return Err(DslError::new(line, col, "numeric overflow"));
                    }
                    Value::Num(r)
                }
                ExprKind::Binary { op, left, right } => {
                    let lv = self.eval_expr(left)?;
                    let rv = self.eval_expr(right)?;
                    let what = format!("operator '{}'", op.symbol());
                    let a = as_num(&lv, &what, line, col)?;
                    let b = as_num(&rv, &what, line, col)?;
                    let r = match op {
                        BinOp::Add => a + b,
                        BinOp::Sub => a - b,
                        BinOp::Mul => a * b,
                        BinOp::Div => {
                            if b == 0.0 {
                                return Err(DslError::new(line, col, "division by zero"));
                            }
                            a / b
                        }
                        BinOp::Rem => {
                            if b == 0.0 {
                                return Err(DslError::new(line, col, "modulo by zero"));
                            }
                            a % b
                        }
                    };
                    if !r.is_finite() {
                        return Err(DslError::new(
                            line,
                            col,
                            "numeric overflow or undefined result",
                        ));
                    }
                    Value::Num(r)
                }
                ExprKind::Call { name, args } => {
                    let mut vals = Vec::with_capacity(args.len());
                    for a in args {
                        vals.push(self.eval_expr(a)?);
                    }
                    self.call_function(name, vals, line, col)?
                }
                ExprKind::Method {
                    receiver,
                    name,
                    args,
                } => {
                    let recv = self.eval_expr(receiver)?;
                    let mut vals = Vec::with_capacity(args.len());
                    for a in args {
                        vals.push(self.eval_expr(a)?);
                    }
                    self.call_method(recv, name, vals, line, col)?
                }
            };
        if let Value::Mesh(m) = &value {
            self.last_mesh = Some(m.clone());
        }
        Ok(value)
    }

    fn call_function(
        &mut self,
        name: &str,
        args: Vec<Value>,
        line: usize,
        col: usize,
    ) -> Result<Value, DslError> {
        match name {
            "box" => {
                check_arity(name, &args, 3, 3, line, col)?;
                let w = expect_num(name, 0, &args[0], line, col)?;
                let d = expect_num(name, 1, &args[1], line, col)?;
                let h = expect_num(name, 2, &args[2], line, col)?;
                make_box(w, d, h)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "sphere" => {
                check_arity(name, &args, 1, 2, line, col)?;
                let r = expect_num(name, 0, &args[0], line, col)?;
                let seg = if args.len() == 2 {
                    expect_count(name, 1, &args[1], 3, 4096, line, col)?
                } else {
                    24
                };
                make_sphere(r, seg)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "cylinder" => {
                check_arity(name, &args, 2, 3, line, col)?;
                let r = expect_num(name, 0, &args[0], line, col)?;
                let h = expect_num(name, 1, &args[1], line, col)?;
                let seg = if args.len() == 3 {
                    expect_count(name, 2, &args[2], 3, 4096, line, col)?
                } else {
                    24
                };
                make_cylinder(r, h, seg)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "cone" => {
                check_arity(name, &args, 2, 3, line, col)?;
                let r = expect_num(name, 0, &args[0], line, col)?;
                let h = expect_num(name, 1, &args[1], line, col)?;
                let seg = if args.len() == 3 {
                    expect_count(name, 2, &args[2], 3, 4096, line, col)?
                } else {
                    24
                };
                make_cone(r, h, seg)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "torus" => {
                check_arity(name, &args, 2, 4, line, col)?;
                let major = expect_num(name, 0, &args[0], line, col)?;
                let minor = expect_num(name, 1, &args[1], line, col)?;
                let sm = if args.len() >= 3 {
                    expect_count(name, 2, &args[2], 3, 4096, line, col)?
                } else {
                    32
                };
                let sn = if args.len() >= 4 {
                    expect_count(name, 3, &args[3], 3, 4096, line, col)?
                } else {
                    16
                };
                make_torus(major, minor, sm, sn)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "wedge" => {
                check_arity(name, &args, 3, 3, line, col)?;
                let w = expect_num(name, 0, &args[0], line, col)?;
                let d = expect_num(name, 1, &args[1], line, col)?;
                let h = expect_num(name, 2, &args[2], line, col)?;
                make_wedge(w, d, h)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "extrude" | "prism" => {
                check_arity(name, &args, 2, 2, line, col)?;
                let poly = expect_polygon(name, 0, &args[0], line, col)?;
                let h = expect_num(name, 1, &args[1], line, col)?;
                make_extrude(&poly, h)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "revolve" => {
                check_arity(name, &args, 1, 2, line, col)?;
                let poly = expect_polygon(name, 0, &args[0], line, col)?;
                let seg = if args.len() == 2 {
                    expect_count(name, 1, &args[1], 3, 4096, line, col)?
                } else {
                    32
                };
                make_revolve(&poly, seg)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "union" | "add" => {
                check_arity(name, &args, 2, 2, line, col)?;
                csg_call(name, &args, CsgOp::Union, line, col)
            }
            "difference" | "subtract" => {
                check_arity(name, &args, 2, 2, line, col)?;
                csg_call(name, &args, CsgOp::Difference, line, col)
            }
            "intersection" | "intersect" => {
                check_arity(name, &args, 2, 2, line, col)?;
                csg_call(name, &args, CsgOp::Intersection, line, col)
            }
            "volume" | "surface_area" | "area" | "triangles" | "vertices" | "watertight"
            | "is_watertight" | "bbox" => {
                check_arity(name, &args, 1, 1, line, col)?;
                let mesh = expect_mesh_arg(name, 0, &args[0], line, col)?;
                match name {
                    "volume" => Ok(Value::Num(mesh.volume())),
                    "surface_area" | "area" => Ok(Value::Num(mesh.surface_area())),
                    "triangles" => Ok(Value::Num(mesh.faces.len() as f64)),
                    "vertices" => Ok(Value::Num(mesh.vertices.len() as f64)),
                    "watertight" | "is_watertight" => Ok(Value::Bool(mesh.is_watertight())),
                    "bbox" => {
                        let (min, max) = mesh.bounds();
                        Ok(Value::List(vec![
                            Value::List(min.iter().map(|v| Value::Num(*v)).collect()),
                            Value::List(max.iter().map(|v| Value::Num(*v)).collect()),
                        ]))
                    }
                    _ => unreachable!(),
                }
            }
            "export" => {
                check_arity(name, &args, 2, 3, line, col)?;
                let mesh = expect_mesh_arg(name, 0, &args[0], line, col)?;
                let path = expect_str(name, 1, &args[1], line, col)?;
                let format = if args.len() == 3 {
                    Some(expect_str(name, 2, &args[2], line, col)?)
                } else {
                    None
                };
                self.write_export(mesh, path, format, line, col)?;
                Ok(Value::Nil)
            }
            "export_stl" => {
                check_arity(name, &args, 2, 2, line, col)?;
                let mesh = expect_mesh_arg(name, 0, &args[0], line, col)?;
                let path = expect_str(name, 1, &args[1], line, col)?;
                self.write_export(mesh, path, Some("binary"), line, col)?;
                Ok(Value::Nil)
            }
            "export_ascii" => {
                check_arity(name, &args, 2, 2, line, col)?;
                let mesh = expect_mesh_arg(name, 0, &args[0], line, col)?;
                let path = expect_str(name, 1, &args[1], line, col)?;
                self.write_export(mesh, path, Some("ascii"), line, col)?;
                Ok(Value::Nil)
            }
            "import" | "import_stl" => {
                check_arity(name, &args, 1, 1, line, col)?;
                let path = expect_str(name, 0, &args[0], line, col)?;
                let mesh = self.read_import(path, line, col)?;
                Ok(Value::Mesh(mesh))
            }
            "print" => {
                if args.is_empty() {
                    return Err(DslError::new(
                        line,
                        col,
                        "print() expects at least 1 argument, got 0",
                    ));
                }
                let text = args
                    .iter()
                    .map(|v| v.display_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                self.prints.push(text);
                Ok(Value::Nil)
            }
            _ => Err(DslError::new(
                line,
                col,
                format!("unknown function '{name}'"),
            )),
        }
    }

    fn call_method(
        &mut self,
        receiver: Value,
        name: &str,
        args: Vec<Value>,
        line: usize,
        col: usize,
    ) -> Result<Value, DslError> {
        let Value::Mesh(mesh) = receiver else {
            return Err(DslError::new(
                line,
                col,
                format!(
                    "method '{name}' must be called on a mesh, got {}",
                    receiver.type_name()
                ),
            ));
        };
        match name {
            "translate" => {
                check_method_arity(name, &args, 3, 3, line, col)?;
                let x = expect_num(name, 0, &args[0], line, col)?;
                let y = expect_num(name, 1, &args[1], line, col)?;
                let z = expect_num(name, 2, &args[2], line, col)?;
                Ok(Value::Mesh(mesh.translated(x, y, z)))
            }
            "rotate" => {
                check_method_arity(name, &args, 3, 3, line, col)?;
                let x = expect_num(name, 0, &args[0], line, col)?;
                let y = expect_num(name, 1, &args[1], line, col)?;
                let z = expect_num(name, 2, &args[2], line, col)?;
                Ok(Value::Mesh(mesh.rotated(x, y, z)))
            }
            "scale" => {
                if args.len() == 1 {
                    let s = expect_num(name, 0, &args[0], line, col)?;
                    mesh.scaled(s, s, s)
                        .map(Value::Mesh)
                        .map_err(|e| DslError::new(line, col, e))
                } else if args.len() == 3 {
                    let sx = expect_num(name, 0, &args[0], line, col)?;
                    let sy = expect_num(name, 1, &args[1], line, col)?;
                    let sz = expect_num(name, 2, &args[2], line, col)?;
                    mesh.scaled(sx, sy, sz)
                        .map(Value::Mesh)
                        .map_err(|e| DslError::new(line, col, e))
                } else {
                    Err(DslError::new(
                        line,
                        col,
                        format!(
                            "method 'scale' expects 1 uniform factor or 3 factors (x, y, z), got {} argument(s)",
                            args.len()
                        ),
                    ))
                }
            }
            "mirror" => {
                let normal: [f64; 3] = match args.len() {
                    1 => match &args[0] {
                        Value::Str(axis) => match axis.to_ascii_lowercase().as_str() {
                            "x" => [1.0, 0.0, 0.0],
                            "y" => [0.0, 1.0, 0.0],
                            "z" => [0.0, 0.0, 1.0],
                            _ => {
                                return Err(DslError::new(
                                    line,
                                    col,
                                    format!(
                                        "mirror(): unknown axis '{axis}' (expected \"x\", \"y\", \"z\" or a normal vector)"
                                    ),
                                ));
                            }
                        },
                        Value::List(items) => {
                            if items.len() != 3 {
                                return Err(DslError::new(
                                    line,
                                    col,
                                    format!(
                                        "mirror(): normal vector must have 3 components, got {}",
                                        items.len()
                                    ),
                                ));
                            }
                            let nx = as_num(&items[0], "mirror(): normal x", line, col)?;
                            let ny = as_num(&items[1], "mirror(): normal y", line, col)?;
                            let nz = as_num(&items[2], "mirror(): normal z", line, col)?;
                            [nx, ny, nz]
                        }
                        other => {
                            return Err(DslError::new(
                                line,
                                col,
                                format!(
                                    "mirror(): argument must be an axis string or a normal vector, got {}",
                                    other.type_name()
                                ),
                            ));
                        }
                    },
                    3 => {
                        let nx = expect_num(name, 0, &args[0], line, col)?;
                        let ny = expect_num(name, 1, &args[1], line, col)?;
                        let nz = expect_num(name, 2, &args[2], line, col)?;
                        [nx, ny, nz]
                    }
                    n => {
                        return Err(DslError::new(
                            line,
                            col,
                            format!(
                                "method 'mirror' expects an axis string, a [nx, ny, nz] list or three numbers, got {n} argument(s)"
                            ),
                        ));
                    }
                };
                mesh.mirrored(normal)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "union" | "add" => {
                check_method_arity(name, &args, 1, 1, line, col)?;
                let other = expect_mesh_arg(name, 0, &args[0], line, col)?;
                csg::union(&mesh, other)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "sub" | "subtract" | "difference" => {
                check_method_arity(name, &args, 1, 1, line, col)?;
                let other = expect_mesh_arg(name, 0, &args[0], line, col)?;
                csg::difference(&mesh, other)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            "intersect" | "intersection" => {
                check_method_arity(name, &args, 1, 1, line, col)?;
                let other = expect_mesh_arg(name, 0, &args[0], line, col)?;
                csg::intersection(&mesh, other)
                    .map(Value::Mesh)
                    .map_err(|e| DslError::new(line, col, e))
            }
            _ => Err(DslError::new(
                line,
                col,
                format!("unknown mesh method '{name}'"),
            )),
        }
    }

    fn write_export(
        &mut self,
        mesh: &Mesh,
        path: &str,
        explicit_format: Option<&str>,
        line: usize,
        col: usize,
    ) -> Result<(), DslError> {
        let rel = sanitize_relative(path)
            .map_err(|e| DslError::new(line, col, format!("export(): {e}")))?;
        let lower = rel
            .to_string_lossy()
            .to_ascii_lowercase()
            .replace('\\', "/");
        let kind = match explicit_format {
            Some(f) => match f.trim().to_ascii_lowercase().as_str() {
                "stl" | "binary" | "stl-binary" | "stl_binary" | "bin" => ExportKind::StlBinary,
                "ascii" | "stl-ascii" | "stl_ascii" | "ascii-stl" | "stla" => ExportKind::StlAscii,
                "obj" | "wavefront" => ExportKind::Obj,
                other => {
                    return Err(DslError::new(
                        line,
                        col,
                        format!(
                            "export(): unknown format '{other}' (use \"stl\", \"binary\", \"ascii\" or \"obj\")"
                        ),
                    ));
                }
            },
            None => {
                if lower.ends_with(".obj") {
                    ExportKind::Obj
                } else if lower.ends_with(".ascii.stl") {
                    ExportKind::StlAscii
                } else if lower.ends_with(".stl") {
                    ExportKind::StlBinary
                } else {
                    return Err(DslError::new(
                        line,
                        col,
                        "export(): cannot infer format from path; use .stl, .ascii.stl or .obj, or pass a third format argument",
                    ));
                }
            }
        };
        let bytes: Vec<u8> = match kind {
            ExportKind::StlBinary => export_stl_binary(mesh),
            ExportKind::StlAscii => export_stl_ascii(mesh).into_bytes(),
            ExportKind::Obj => export_obj(mesh).into_bytes(),
        };
        let target = self.out_dir.join(&rel);
        if let Some(parent) = target.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| {
                    DslError::new(
                        line,
                        col,
                        format!(
                            "export(): cannot create directory {}: {e}",
                            parent.display()
                        ),
                    )
                })?;
            }
        }
        fs::write(&target, &bytes).map_err(|e| {
            DslError::new(
                line,
                col,
                format!("export(): cannot write {}: {e}", target.display()),
            )
        })?;
        let name = rel.to_string_lossy().replace('\\', "/");
        self.exports.push(ExportRecord {
            name,
            format: kind.name().to_string(),
            bytes: bytes.len(),
            metrics: mesh.metrics(),
        });
        Ok(())
    }

    fn read_import(&self, path: &str, line: usize, col: usize) -> Result<Mesh, DslError> {
        let rel = sanitize_relative(path)
            .map_err(|e| DslError::new(line, col, format!("import(): {e}")))?;
        let target = self.base_dir.join(&rel);
        let data = fs::read(&target).map_err(|e| {
            DslError::new(
                line,
                col,
                format!("import(): cannot read {}: {e}", target.display()),
            )
        })?;
        import_stl(&data).map_err(|e| DslError::new(line, col, format!("import(): {e}")))
    }
}

fn csg_call(
    name: &str,
    args: &[Value],
    op: CsgOp,
    line: usize,
    col: usize,
) -> Result<Value, DslError> {
    let a = expect_mesh_arg(name, 0, &args[0], line, col)?;
    let b = expect_mesh_arg(name, 1, &args[1], line, col)?;
    let result = match op {
        CsgOp::Union => csg::union(a, b),
        CsgOp::Difference => csg::difference(a, b),
        CsgOp::Intersection => csg::intersection(a, b),
    };
    result
        .map(Value::Mesh)
        .map_err(|e| DslError::new(line, col, e))
}

fn check_arity(
    name: &str,
    args: &[Value],
    min: usize,
    max: usize,
    line: usize,
    col: usize,
) -> Result<(), DslError> {
    let got = args.len();
    if got < min || got > max {
        let want = if min == max {
            format!("{min}")
        } else {
            format!("{min} to {max}")
        };
        return Err(DslError::new(
            line,
            col,
            format!("{name}() expects {want} argument(s), got {got}"),
        ));
    }
    Ok(())
}

fn check_method_arity(
    name: &str,
    args: &[Value],
    min: usize,
    max: usize,
    line: usize,
    col: usize,
) -> Result<(), DslError> {
    let got = args.len();
    if got < min || got > max {
        let want = if min == max {
            format!("{min}")
        } else {
            format!("{min} to {max}")
        };
        return Err(DslError::new(
            line,
            col,
            format!("method '{name}' expects {want} argument(s), got {got}"),
        ));
    }
    Ok(())
}

fn as_num(v: &Value, what: &str, line: usize, col: usize) -> Result<f64, DslError> {
    match v {
        Value::Num(n) if n.is_finite() => Ok(*n),
        Value::Num(_) => Err(DslError::new(line, col, format!("{what} must be finite"))),
        other => Err(DslError::new(
            line,
            col,
            format!("{what} must be a number, got {}", other.type_name()),
        )),
    }
}

fn expect_num(func: &str, idx: usize, v: &Value, line: usize, col: usize) -> Result<f64, DslError> {
    as_num(v, &format!("{func}(): argument {}", idx + 1), line, col)
}

fn expect_str<'a>(
    func: &str,
    idx: usize,
    v: &'a Value,
    line: usize,
    col: usize,
) -> Result<&'a str, DslError> {
    match v {
        Value::Str(s) => Ok(s.as_str()),
        other => Err(DslError::new(
            line,
            col,
            format!(
                "{func}(): argument {} must be a string, got {}",
                idx + 1,
                other.type_name()
            ),
        )),
    }
}

fn expect_mesh_arg<'a>(
    func: &str,
    idx: usize,
    v: &'a Value,
    line: usize,
    col: usize,
) -> Result<&'a Mesh, DslError> {
    match v {
        Value::Mesh(m) => Ok(m),
        other => Err(DslError::new(
            line,
            col,
            format!(
                "{func}(): argument {} must be a mesh, got {}",
                idx + 1,
                other.type_name()
            ),
        )),
    }
}

fn expect_count(
    func: &str,
    idx: usize,
    v: &Value,
    min: usize,
    max: usize,
    line: usize,
    col: usize,
) -> Result<usize, DslError> {
    let n = expect_num(func, idx, v, line, col)?;
    if n.fract() != 0.0 || n < min as f64 || n > max as f64 {
        return Err(DslError::new(
            line,
            col,
            format!(
                "{func}(): argument {} must be an integer between {min} and {max}, got {}",
                idx + 1,
                fmt_number(n)
            ),
        ));
    }
    Ok(n as usize)
}

fn expect_polygon(
    func: &str,
    idx: usize,
    v: &Value,
    line: usize,
    col: usize,
) -> Result<Vec<[f64; 2]>, DslError> {
    let Value::List(items) = v else {
        return Err(DslError::new(
            line,
            col,
            format!(
                "{func}(): argument {} must be a list of [x, y] pairs, got {}",
                idx + 1,
                v.type_name()
            ),
        ));
    };
    let mut pts = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let Value::List(pair) = item else {
            return Err(DslError::new(
                line,
                col,
                format!("{func}(): point {i} must be an [x, y] pair"),
            ));
        };
        if pair.len() != 2 {
            return Err(DslError::new(
                line,
                col,
                format!(
                    "{func}(): point {i} must have 2 coordinates, got {}",
                    pair.len()
                ),
            ));
        }
        let x = as_num(&pair[0], &format!("{func}(): point {i} x"), line, col)?;
        let y = as_num(&pair[1], &format!("{func}(): point {i} y"), line, col)?;
        pts.push([x, y]);
    }
    Ok(pts)
}

/// Resolve a script-supplied relative path beneath a base directory. Absolute
/// paths, drive prefixes and `..` traversal are rejected so DSL scripts cannot
/// read or write outside the directory the host chose for them.
fn sanitize_relative(path: &str) -> Result<PathBuf, String> {
    if path.trim().is_empty() {
        return Err("path must not be empty".into());
    }
    let p = Path::new(path);
    if p.is_absolute() {
        return Err(format!("absolute paths are not allowed ('{path}')"));
    }
    let mut out = PathBuf::new();
    for comp in p.components() {
        match comp {
            Component::Normal(c) => {
                let Some(s) = c.to_str() else {
                    return Err("path is not valid UTF-8".into());
                };
                if s.contains(':') {
                    return Err(format!("path contains ':' ('{path}')"));
                }
                out.push(s);
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!(
                    "path must stay inside the working directory ('{path}')"
                ));
            }
        }
    }
    if out.as_os_str().is_empty() {
        return Err(format!("path '{path}' does not name a file"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;
    use std::sync::atomic::{AtomicU64, Ordering};

    static CTR: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let n = CTR.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("millmesh-dsl-{}-{}-{}", std::process::id(), tag, n));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn eval(src: &str) -> Result<RunResult, DslError> {
        Runner::new(".", ".").run(src)
    }

    fn eval_num(src: &str) -> f64 {
        match eval(src).unwrap().value {
            Value::Num(n) => n,
            other => panic!("expected number, got {other:?}"),
        }
    }

    #[test]
    fn arithmetic_precedence_and_unary() {
        assert_eq!(eval_num("1 + 2 * 3"), 7.0);
        assert_eq!(eval_num("(1 + 2) * 3"), 9.0);
        assert_eq!(eval_num("2 * -3 + 10 % 4"), -4.0);
        assert_eq!(eval_num("7 / 2"), 3.5);
        assert_eq!(eval_num("--5"), 5.0);
        assert_eq!(eval_num("1e2 + .5"), 100.5);
        assert_eq!(eval_num("10 - 4 - 3"), 3.0); // left associative
        assert!(eval("1 / 0")
            .unwrap_err()
            .message
            .contains("division by zero"));
        assert!(eval("5 % 0")
            .unwrap_err()
            .message
            .contains("modulo by zero"));
        assert!(eval("1 + \"x\"")
            .unwrap_err()
            .message
            .contains("must be a number"));
    }

    #[test]
    fn comments_strings_lists_and_variables() {
        let src = r#"
            /* block /* nested */ comment */
            x = 10; // line comment
            # hash comment
            name = "mill\"mesh\n";
            flag = true;
            list = [1, 2.5, [3, 4], "s", ];
            print(name, x);
            x * 2 + 1
        "#;
        let mut runner = Runner::new(".", ".");
        let res = runner.run(src).unwrap();
        assert_eq!(res.value, Value::Num(21.0));
        assert_eq!(res.prints, vec!["mill\"mesh\n 10".to_string()]);
        assert_eq!(
            runner.env_var("name"),
            Some(&Value::Str("mill\"mesh\n".to_string()))
        );
        assert_eq!(runner.env_var("flag"), Some(&Value::Bool(true)));
        match runner.env_var("list") {
            Some(Value::List(items)) => assert_eq!(items.len(), 4),
            other => panic!("unexpected list var: {other:?}"),
        }
        // Environment persists between runs; prints and exports reset.
        let res2 = runner.run("x + 5").unwrap();
        assert_eq!(res2.value, Value::Num(15.0));
        assert!(res2.prints.is_empty());
    }

    #[test]
    fn required_bracket_example_works() {
        let dir = temp_dir("bracket");
        let src = r#"
            bracket = box(40, 30, 4).sub(cylinder(3, 10).translate(10, 10, 0)).sub(cylinder(3, 10).translate(30, 10, 0));
            export(bracket, "bracket.stl");
            print(volume(bracket));
        "#;
        let mut runner = Runner::new(&dir, &dir);
        let res = runner.run(src).unwrap();
        assert_eq!(res.prints.len(), 1);
        let printed: f64 = res.prints[0].parse().unwrap();
        let poly_area = 0.5 * 24.0 * 9.0 * (2.0 * PI / 24.0).sin();
        let expected = 4800.0 - 2.0 * poly_area * 4.0;
        assert!(
            (printed - expected).abs() < 0.05,
            "printed {printed}, expected {expected}"
        );
        assert_eq!(res.exports.len(), 1);
        assert_eq!(res.exports[0].name, "bracket.stl");
        assert_eq!(res.exports[0].format, "stl-binary");
        let path = dir.join("bracket.stl");
        assert!(path.exists());
        let bytes = fs::read(&path).unwrap();
        assert_eq!(bytes.len(), res.exports[0].bytes);
        let back = import_stl(&bytes).unwrap();
        assert!((back.volume() - printed).abs() < 0.05);
        assert!(
            res.exports[0].metrics.watertight,
            "bracket should be watertight"
        );
        assert_eq!(res.exports[0].metrics.triangles, back.faces.len());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_formats_and_import_roundtrip() {
        let dir = temp_dir("export");
        let src = r#"
            m = box(10, 20, 30);
            export(m, "m.stl");
            export(m, "m.ascii.stl");
            export(m, "m.obj");
            export_stl(m, "m_bin2.stl");
            export_ascii(m, "m_ascii2.stl");
            export(m, "nested/dir/m3.stl");
            export(m, "custom.dat", "obj");
            back = import("m.stl");
            print(volume(back), watertight(back), triangles(back));
        "#;
        let mut runner = Runner::new(&dir, &dir);
        let res = runner.run(src).unwrap();
        assert_eq!(res.prints, vec!["6000 true 12".to_string()]);
        assert_eq!(res.exports.len(), 7);
        // The imported mesh produces no export record; the 7 exports above do.
        let formats: Vec<&str> = res.exports.iter().map(|e| e.format.as_str()).collect();
        let expected = vec![
            "stl-binary",
            "stl-ascii",
            "obj",
            "stl-binary",
            "stl-ascii",
            "stl-binary",
            "obj",
        ];
        assert_eq!(formats, expected);
        for rel in [
            "m.stl",
            "m.ascii.stl",
            "m.obj",
            "m_bin2.stl",
            "m_ascii2.stl",
            "nested/dir/m3.stl",
            "custom.dat",
        ] {
            assert!(dir.join(rel).exists(), "missing {rel}");
        }
        let obj = fs::read_to_string(dir.join("m.obj")).unwrap();
        assert_eq!(obj.lines().filter(|l| l.starts_with("f ")).count(), 12);
        let ascii = fs::read_to_string(dir.join("m.ascii.stl")).unwrap();
        assert!(ascii.starts_with("solid millmesh"));
        let (_, fmt) =
            crate::io::import_stl_with_format(&fs::read(dir.join("m.stl")).unwrap()).unwrap();
        assert_eq!(fmt, crate::io::StlFormat::Binary);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn methods_csg_scale_mirror_and_queries() {
        let a = eval("box(10, 10, 10)").unwrap();
        assert!(matches!(a.value, Value::Mesh(_)));
        assert_eq!(
            eval_num("volume(box(10, 10, 10).union(box(10, 10, 10).translate(5, 0, 0)))"),
            1500.0
        );
        assert_eq!(
            eval_num("volume(box(10, 10, 10).intersect(box(10, 10, 10).translate(5, 0, 0)))"),
            500.0
        );
        assert_eq!(
            eval_num("volume(box(10, 10, 10).sub(box(10, 10, 10).translate(5, 0, 0)))"),
            500.0
        );
        assert_eq!(
            eval_num("volume(box(10, 10, 10).sub(box(4, 4, 20).translate(3, 3, -5)))"),
            840.0
        );
        assert_eq!(
            eval_num("volume(difference(box(10, 10, 10), box(4, 4, 20).translate(3, 3, -5)))"),
            840.0
        );
        assert_eq!(
            eval_num("volume(intersection(box(4,4,4), box(4,4,4).translate(2,2,2)))"),
            8.0
        );
        assert_eq!(
            eval_num("volume(union(box(2,2,2), box(2,2,2).translate(4,0,0)))"),
            16.0
        );

        let src = r#"
            m = box(2, 3, 4).scale(2).mirror("x");
            print(volume(m), watertight(m), triangles(m));
            bbox(m)
        "#;
        let res = eval(src).unwrap();
        assert_eq!(res.prints, vec!["192 true 12".to_string()]);
        assert_eq!(
            res.value,
            Value::List(vec![
                Value::List(vec![Value::Num(-4.0), Value::Num(0.0), Value::Num(0.0)]),
                Value::List(vec![Value::Num(0.0), Value::Num(6.0), Value::Num(8.0)]),
            ])
        );
        // Mirror via normal vector, rotate and per-axis scale.
        assert_eq!(
            eval_num("volume(box(2, 3, 4).scale(2, 1, 1).rotate(0, 0, 90))"),
            48.0
        );
        let mirrored = eval("box(2, 3, 4).mirror([1, 0, 0])").unwrap().value;
        if let Value::Mesh(m) = mirrored {
            assert!(m.signed_volume() > 0.0);
            assert!(m.is_watertight());
        } else {
            panic!("expected mesh");
        }
    }

    #[test]
    fn primitives_and_revolve_in_dsl() {
        assert!(eval_num("volume(sphere(10, 32))") > 4100.0);
        assert!(eval_num("volume(cylinder(5, 12, 32))") > 900.0);
        assert!(eval_num("volume(cone(4, 9, 48))") > 140.0);
        assert!(eval_num("volume(torus(10, 2, 48, 24))") > 770.0);
        assert_eq!(eval_num("volume(wedge(3, 4, 5))"), 30.0);
        assert_eq!(
            eval_num("volume(prism([[0,0],[4,0],[4,2],[2,2],[2,4],[0,4]], 3))"),
            36.0
        );
        assert_eq!(
            eval_num("volume(extrude([[0,0],[4,0],[4,2],[2,2],[2,4],[0,4]], 3))"),
            36.0
        );
        let src = r#"
            v = revolve([[0,0],[1,0],[1,2],[0,2]], 32);
            print(watertight(v), area(v), triangles(v))
        "#;
        let res = eval(src).unwrap();
        let parts: Vec<&str> = res.prints[0].split_whitespace().collect();
        assert_eq!(parts[0], "true");
        assert!(parts[1].parse::<f64>().unwrap() > 12.0);
        assert!(parts[2].parse::<f64>().unwrap() == 128.0);
    }

    #[test]
    fn runtime_and_parse_errors() {
        let err = eval("x + 1").unwrap_err();
        assert!(err.message.contains("undefined variable 'x'"));
        assert_eq!(err.line, 1);
        let err = eval("box(1, 2)").unwrap_err();
        assert!(err.message.contains("expects 3 argument(s), got 2"));
        let err = eval("box(1, 2, 3).nope(1)").unwrap_err();
        assert!(err.message.contains("unknown mesh method 'nope'"));
        let err = eval("box(1, 2, 3).sub(5)").unwrap_err();
        assert!(err.message.contains("must be a mesh"));
        let err = eval("5 .translate(1, 2, 3)").unwrap_err();
        assert!(err.message.contains("must be called on a mesh"));
        let err = eval("box(-1, 2, 3)").unwrap_err();
        assert!(err.message.contains("positive finite"));
        let err = eval("sphere(2, 2)").unwrap_err();
        assert!(err.message.contains("integer between 3 and 4096"));
        let err = eval("extrude([[0,0],[1,0]], 2)").unwrap_err();
        assert!(err.message.contains("at least 3"));
        let err = eval("box(1,2,3").unwrap_err();
        assert!(
            err.message.contains("expected ',' or ')'"),
            "got {}",
            err.message
        );
        let err = eval("box(1,2,3) box(1,1,1)").unwrap_err();
        assert!(err.message.contains("expected ';'"));
        let err = eval("1 + ").unwrap_err();
        assert!(err.message.contains("unexpected end of input"));
        let err = eval("$").unwrap_err();
        assert!(err.message.contains("unexpected character"));
        let err = eval("\"oops").unwrap_err();
        assert!(err.message.contains("unterminated string"));
        let err = eval("x = 1; x = ").unwrap_err();
        assert!(err.message.contains("expected expression"));
        let err = eval("print()").unwrap_err();
        assert!(err.message.contains("at least 1"));
        let err = eval("box(1,1,1).scale(0)").unwrap_err();
        assert!(err.message.contains("non-zero"));
        let err = eval("box(1,1,1).mirror(\"w\")").unwrap_err();
        assert!(err.message.contains("unknown axis"));
        let err = eval("box(1,1,1) + 1").unwrap_err();
        assert!(err.message.contains("must be a number"));
    }

    #[test]
    fn export_paths_cannot_escape_out_dir() {
        let root = temp_dir("paths");
        let out = root.join("out");
        fs::create_dir_all(&out).unwrap();
        for src in [
            "export(box(1,1,1), \"../evil.stl\");",
            "export(box(1,1,1), \"sub/../../evil.stl\");",
            "export(box(1,1,1), \"/abs/evil.stl\");",
            "export(box(1,1,1), \"C:/evil.stl\");",
            "export(box(1,1,1), \"\");",
            "export(box(1,1,1), \"no_extension\");",
            "export(box(1,1,1), \"x.stl\", \"bogus\");",
            "import(\"../secret.stl\");",
        ] {
            let mut runner = Runner::new(&root, &out);
            assert!(runner.run(src).is_err(), "expected rejection for {src}");
        }
        assert!(!root.join("evil.stl").exists());
        // A normal nested relative path works.
        let mut runner = Runner::new(&root, &out);
        runner.run("export(box(1,1,1), \"parts/ok.stl\");").unwrap();
        assert!(out.join("parts/ok.stl").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn parser_ast_shapes() {
        let p = parse_program("x = 1 + 2 * 3; f(x).g(4);").unwrap();
        assert_eq!(p.statements.len(), 2);
        assert!(matches!(p.statements[0], Stmt::Assign { .. }));
        match &p.statements[1] {
            Stmt::Expr(e) => match &e.kind {
                ExprKind::Method {
                    name,
                    args,
                    receiver,
                } => {
                    assert_eq!(name, "g");
                    assert_eq!(args.len(), 1);
                    assert!(matches!(receiver.kind, ExprKind::Call { .. }));
                }
                other => panic!("unexpected expression {other:?}"),
            },
            other => panic!("unexpected statement {other:?}"),
        }
        let empty = parse_program("  // only a comment\n").unwrap();
        assert!(empty.statements.is_empty());
    }

    #[test]
    fn utf8_bom_is_stripped_from_source() {
        // PowerShell 5.1 `Set-Content -Encoding UTF8` and many Windows editors
        // prepend U+FEFF. It must be ignored at the start of a program.
        let mut runner = Runner::new(".", ".");
        let res = runner
            .run("\u{feff}// BOM then a comment\nx = box(2, 3, 4);\nprint(volume(x));\n")
            .unwrap();
        assert_eq!(res.prints, vec!["24".to_string()]);
        let program = parse_program("\u{feff}1 + 2").unwrap();
        assert_eq!(program.statements.len(), 1);
        assert_eq!(
            runner.run("\u{feff}volume(box(2, 3, 4))").unwrap().value,
            Value::Num(24.0)
        );
    }

    #[test]
    fn unicode_surrogate_pairs_in_string_escapes() {
        let res = eval(r#"print("\u0041\u00e9\uD83D\uDE00")"#).unwrap();
        assert_eq!(res.prints, vec!["A\u{e9}\u{1F600}".to_string()]);
        for bad in [
            r#""\uD83D""#,
            r#""\uDE00""#,
            r#""\uD83Dx""#,
            r#""\uD83D\u0041""#,
        ] {
            let err = eval(bad).unwrap_err();
            assert!(err.message.contains("surrogate"), "{bad}: {err}");
        }
    }
}
