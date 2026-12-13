//! `statements_shape`: pascal-preparse.ts:684-773.

use super::comments::comment_or_string_end;
use super::statements::{ends_statement, first_word, FirstWord, Shape};
use super::units::{is_space, unit_at, COLON, DOT, EQ, LBRACKET, LPAREN, QUOTE, RBRACKET, RPAREN, SEMI};
use super::words::{is_ident_start, lower_slice, word_end};

/// How the branch starts: the fork's START_NONE, START_STATEMENT, START_CALL and START_NAME.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Start {
    #[default]
    Unknown,
    Statement,
    Call,
    Name,
}

/// Whether the code from `from` to `to`, a conditional's branch, holds whole statements: its blocks and brackets
/// close, every `if` has its `then` and every `while`, `for`, `with` and `on` its `do`, and it ends where a statement
/// can. It must start with a statement's keyword, assign at its top level or call a routine (`Foo(…)`, `A.B(…)`);
/// with `bare`, a lone name counts too (`Exit`, `List.Clear;`), which after a case label could just as well be a type.
pub(crate) fn statements_shape(s: &[u16], from: usize, to: usize, bare: bool) -> Shape {
    let mut r = Reader::default();
    let mut i = from;
    while i < to {
        if let Some(k) = comment_or_string_end(s, i) {
            if s[i] == QUOTE {
                r.tokens += 1;
                r.name = 0;
                r.last = "'".to_string();
            }
            i = k;
            continue;
        }
        let c = s[i];
        if is_space(c) {
            i += 1;
            continue;
        }
        r.tokens += 1;
        if is_ident_start(c) {
            let e = word_end(s, i + 1);
            // Only words up to `inherited`'s length are read by name.
            if !r.word(if e - i <= 9 { lower_slice(s, i, e) } else { "word".to_string() }) {
                return Shape::NotStatements;
            }
            i = e;
        } else if (48..=57).contains(&c) {
            r.name = 0;
            r.last = "0".to_string();
            i = word_end(s, i + 1);
        } else if c == COLON && unit_at(s, i + 1) == EQ {
            if r.depth == 0 && r.start != Start::Call {
                r.start = Start::Statement;
            }
            r.name = 0;
            r.last = ":=".to_string();
            i += 2;
        } else if r.punctuation(c) {
            i += 1;
        } else {
            return Shape::NotStatements;
        }
    }
    r.finish(bare)
}

/// What the scan has read so far.
#[derive(Default)]
struct Reader {
    /// An open block each: true for a `repeat`, which `until` closes.
    blocks: Vec<bool>,
    depth: i32,
    /// `if`, `while`, `for`, `with` and `on` still waiting for their `then` or `do`.
    heads: i32,
    tokens: u32,
    start: Start,
    /// Reading the first dotted name: 1 after a part of it, 2 after its `.`, 0 when done.
    name: u8,
    /// The last token: a word lowercased (`word` when long), `0` for a number, else its text.
    last: String,
}

impl Reader {
    /// Reads a lowercased word; false when it closes a block it didn't open.
    fn word(&mut self, word: String) -> bool {
        match word.as_str() {
            "begin" | "try" | "case" | "asm" => self.blocks.push(false),
            "repeat" => self.blocks.push(true),
            "end" if self.blocks.pop() != Some(false) => return false,
            "until" if self.blocks.pop() != Some(true) => return false,
            "if" | "while" | "for" | "with" | "on" => self.heads += 1,
            "then" | "do" => self.heads -= 1,
            _ => {}
        }
        match (self.tokens, first_word(&word)) {
            (1, FirstWord::Statement) => self.start = Start::Statement,
            (1, FirstWord::Name) => self.name = 1,
            (1, FirstWord::Neither) => {}
            _ => self.name = if self.name == 2 { 1 } else { 0 },
        }
        self.last = word;
        true
    }

    /// Reads a character other than a word, number or `:=`; false when it closes a bracket it didn't open.
    fn punctuation(&mut self, c: u16) -> bool {
        match c {
            LPAREN | LBRACKET => {
                if c == LPAREN && self.name == 1 && self.start == Start::Unknown {
                    self.start = Start::Call;
                }
                self.depth += 1;
            }
            RPAREN | RBRACKET => {
                self.depth -= 1;
                if self.depth < 0 {
                    return false;
                }
            }
            SEMI if self.name == 1 && self.start == Start::Unknown => self.start = Start::Name,
            _ => {}
        }
        self.name = if c == DOT && self.name == 1 { 2 } else { 0 };
        self.last = String::from_utf16_lossy(&[c]);
        true
    }

    fn finish(mut self, bare: bool) -> Shape {
        if self.tokens == 0 {
            return Shape::Empty;
        }
        if self.depth != 0 || !self.blocks.is_empty() || self.heads != 0 {
            return Shape::NotStatements;
        }
        if self.name == 1 && self.start == Start::Unknown {
            self.start = Start::Name;
        }
        if self.start == Start::Unknown || (self.start == Start::Name && !bare) || !ends_statement(&self.last) {
            return Shape::NotStatements;
        }
        if self.last == ";" {
            Shape::StatementsSemi
        } else {
            Shape::Statements
        }
    }
}
