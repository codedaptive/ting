//! `ExprScan::punct`: the punctuation branch of the fork's `scanExpression` (`src/extraction/vue-template-calls.ts`).

use super::{identifiers, previous_non_ws, skip_ws, ExprScan, OpenParen, PrevToken};

impl ExprScan<'_> {
    /// Reads the punctuation at `i` and returns where the scan goes on. A `(` opens a group (a `function`'s
    /// parameter list when one is pending); a `)` closes the innermost, binds a parameter list's names, and drops
    /// the call it closed when a `{` follows (an object literal's method shorthand, not a call); `=>` binds the
    /// arrow's parameters (the identifier just before, or the group that ends just before); `.`, `?.` and `...`
    /// set what the next word is. Anything else is passed over. Every token but `(` clears the last identifier.
    pub(crate) fn punct(&mut self, i: usize) -> usize {
        let s = self.s;
        let c = s[i];
        let next = s.get(i + 1).copied();
        if c == b'(' {
            self.parens.push(OpenParen { open: i, call: None, params: self.function_pending });
            self.function_pending = false;
            self.prev = PrevToken::Start;
            return i + 1;
        }
        let last_ident = self.last_ident.take();
        let (prev, after) = match c {
            b')' => {
                if let Some(paren) = self.parens.pop() {
                    self.last_group = Some((paren.open, i));
                    if paren.params {
                        self.params.extend(identifiers(&s[paren.open + 1..i]));
                    }
                    if let Some(call) = paren.call.filter(|_| s.get(skip_ws(s, i + 1, self.end)) == Some(&b'{')) {
                        self.found[call].1 = true;
                    }
                }
                (PrevToken::Operand, i + 1)
            }
            b'=' if next == Some(b'>') => {
                if let Some(ident) = last_ident {
                    self.params.insert(ident);
                } else if let Some((open, close)) = self.last_group {
                    if previous_non_ws(s, i, self.start) == Some(close) {
                        self.params.extend(identifiers(&s[open + 1..close]));
                    }
                }
                (PrevToken::Start, i + 2)
            }
            b'.' if next == Some(b'.') && s.get(i + 2) == Some(&b'.') => (PrevToken::Start, i + 3),
            b'.' => (PrevToken::Dot, i + 1),
            b'?' if next == Some(b'.') && !s.get(i + 2).is_some_and(u8::is_ascii_digit) => (PrevToken::Dot, i + 2),
            b']' | b'}' => (PrevToken::Operand, i + 1),
            _ => (PrevToken::Start, i + 1),
        };
        self.prev = prev;
        after
    }
}
