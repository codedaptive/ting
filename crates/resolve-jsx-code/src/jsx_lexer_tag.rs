//! One step in an element's opening tag (4fdda779 jsx-code.ts:420-487).

use resolve_jsx_tokens::find_from;
use resolve_jsx_tokens::is_id_start;
use resolve_jsx_tokens::is_space;
use crate::jsx_lexer::JsxLexer;
use resolve_jsx_tokens::line_end;
use resolve_jsx_tokens::Mode;
use resolve_jsx_tokens::name_end;
use resolve_jsx_tokens::skip_space;

impl JsxLexer {
    /// False when the file is given up.
    pub fn tag(&mut self, c: u32) -> bool {
        let i = self.i;
        if is_space(c) {
            self.i = i + 1;
            return true;
        }
        match c {
            62 => {
                self.top().mode = Mode::Children;
                self.i = i + 1;
                true
            }
            47 => self.tag_slash(),
            123 => {
                self.code_frame();
                self.i = i + 1;
                true
            }
            _ if is_id_start(c) => self.attribute(),
            _ => self.reread(),
        }
    }

    /// `/>` closes the element; a comment is blanked; anything else is code read as a tag.
    fn tag_slash(&mut self) -> bool {
        let i = self.i;
        let d = self.c(i + 1);
        if d == 62 {
            self.i = i + 2;
            self.close_element();
            return true;
        }
        if d == 47 {
            let end = line_end(&self.src, i);
            self.blank(i, end);
            self.i = end;
            return true;
        }
        if d == 42 {
            if let Some(end) = find_from(&self.src, "*/", i + 2) {
                self.blank(i, end + 2);
                self.i = end + 2;
                return true;
            }
        }
        self.reread()
    }

    /// An attribute's name, and its value: a string (blanked), a `{…}` or an element.
    fn attribute(&mut self) -> bool {
        let end = name_end(&self.src, self.i + 1);
        let eq = skip_space(&self.src, end);
        if self.c(eq) != 61 {
            self.i = end;
            return true;
        }
        let value = skip_space(&self.src, eq + 1);
        let q = self.c(value);
        if q == 34 || q == 39 {
            // JSX strings have no escapes and may span lines.
            let quote = if q == 34 { "\"" } else { "'" };
            let Some(close) = find_from(&self.src, quote, value + 1) else {
                return self.reread();
            };
            self.blank(value + 1, close);
            self.i = close + 1;
            return true;
        }
        if q == 123 {
            self.code_frame();
            self.i = value + 1;
            return true;
        }
        let next = self.c(value + 1);
        if q == 60 && (next == 62 || is_id_start(next)) && self.open_element(value) {
            return true;
        }
        self.reread()
    }
}
