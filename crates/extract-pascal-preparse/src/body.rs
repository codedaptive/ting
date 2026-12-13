//! `holds_body`: pascal-preparse.ts:503-551.

use super::comments::comment_or_string_end;
use super::units::{is_space, QUOTE};
use super::words::{is_ident_start, is_routine_keyword, lower_slice, word_end};

/// Whether the code from `from` to `to` is a routine's locals and body, the one conditional the grammar reads right
/// after a routine's header: it ends with the `end;` of a block that no routine declared in it owns. Code that closes
/// a block it didn't open (a local class type) counts as a body too, so it stays the way the grammar reads it.
pub(crate) fn holds_body(s: &[u16], from: usize, to: usize) -> bool {
    let mut blocks = Blocks::default();
    let mut last = String::new();
    let mut before_last = String::new();
    let mut i = from;
    while i < to {
        if let Some(k) = comment_or_string_end(s, i) {
            if s[i] == QUOTE {
                before_last = std::mem::replace(&mut last, "'".to_string());
            }
            i = k;
            continue;
        }
        let c = s[i];
        if is_ident_start(c) {
            let e = word_end(s, i + 1);
            // Only words up to `constructor`'s length are read by name.
            let word = if e - i <= 11 { lower_slice(s, i, e) } else { "word".to_string() };
            if blocks.closes_unopened(&word, &last) {
                return true;
            }
            before_last = std::mem::replace(&mut last, word);
            i = e;
            continue;
        }
        if !is_space(c) {
            before_last = std::mem::replace(&mut last, String::from_utf16_lossy(&[c]));
        }
        i += 1;
    }
    blocks.open.is_empty() && blocks.own && before_last == "end" && last == ";"
}

/// The blocks a branch has open and the routines declared at its top level.
#[derive(Default)]
struct Blocks {
    open: Vec<String>,
    /// Routines declared at the top whose body hasn't come yet.
    pending: u32,
    /// Whether the last top-level block is no declared routine's.
    own: bool,
}

impl Blocks {
    /// Reads `word`, the token before it being `last`; true when it is an `end` closing a block it didn't open.
    fn closes_unopened(&mut self, word: &str, last: &str) -> bool {
        if self.open.is_empty() {
            if is_routine_keyword(word) && (last.is_empty() || last == ";") {
                self.pending += 1;
            } else if (word == "forward" || word == "external") && self.pending > 0 {
                self.pending -= 1;
            }
        }
        match word {
            "end" => return self.open.pop().is_none(),
            "begin" | "asm" => {
                if self.open.is_empty() {
                    self.own = self.pending == 0;
                    if !self.own {
                        self.pending -= 1;
                    }
                }
                self.open.push(word.to_string());
            }
            "try" | "record" => self.open.push(word.to_string()),
            "case" if self.open.last().map(String::as_str) != Some("record") => self.open.push(word.to_string()),
            _ => {}
        }
        false
    }
}
