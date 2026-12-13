//! One step among code (4fdda779 jsx-code.ts:246-345); slashes, `<` and the punctuation after identifiers are in
//! `jsx_lexer_code_slash.rs` and `jsx_lexer_code_rest.rs`.

use resolve_jsx_tokens::BEFORE_EXPRESSION;
use resolve_jsx_tokens::Frame;
use resolve_jsx_tokens::is_id_part;
use resolve_jsx_tokens::is_id_start;
use resolve_jsx_tokens::is_space;
use crate::jsx_lexer::JsxLexer;
use resolve_jsx_tokens::Mode;
use resolve_jsx_tokens::Root;
use resolve_jsx_tokens::string_end;

impl JsxLexer {
    /// One step among code. False when the file is given up.
    pub fn code(&mut self, c: u32) -> bool {
        let i = self.i;
        match c {
            _ if is_space(c) => {
                self.i = i + 1;
                true
            }
            47 => self.code_slash(),
            34 | 39 => match string_end(&self.src, i) {
                None => self.reread(),
                Some(end) => {
                    self.blank(i + 1, end);
                    self.ends_expression(end + 1);
                    true
                }
            },
            96 => {
                self.stack.push(Frame::new(Mode::Template, (0, 0)));
                self.i = i + 1;
                true
            }
            60 => self.code_lt(),
            123 => {
                self.top().braces += 1;
                self.starts_expression(i + 1);
                true
            }
            125 => self.code_close_brace(),
            _ if is_id_start(c) => {
                let mut end = i + 1;
                while end < self.n && is_id_part(self.c(end)) {
                    end += 1;
                }
                let word: String = self.src[i..end].iter().collect();
                self.expr_end = self.after_dot || !BEFORE_EXPRESSION.contains(&word.as_str());
                self.after_dot = false;
                self.i = end;
                true
            }
            _ => self.code_rest(c),
        }
    }

    /// A `<` among code: an element where an expression can start, else an operator.
    fn code_lt(&mut self) -> bool {
        let i = self.i;
        let d = self.c(i + 1);
        if !self.expr_end && (d == 62 || is_id_start(d)) && !self.operators.contains(&i) {
            self.roots.push(Root {
                at: i,
                depth: self.stack.len(),
                blanks: self.blanks.len(),
            });
            return self.open_element(i) || self.reread();
        }
        // `</` among code: a closing tag read as code.
        if d == 47 {
            return self.reread();
        }
        self.starts_expression(i + if d == 60 || d == 61 { 2 } else { 1 });
        true
    }

    /// A `}` among code: one this frame opened, else the end of a JSX `{…}` or of a template's `${…}`.
    fn code_close_brace(&mut self) -> bool {
        let i = self.i;
        if self.top().braces > 0 {
            self.top().braces -= 1;
            self.starts_expression(i + 1);
            return true;
        }
        if self.stack.len() == 1 {
            return self.reread();
        }
        self.stack.pop();
        self.i = i + 1;
        true
    }
}
