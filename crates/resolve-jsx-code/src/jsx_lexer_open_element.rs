//! Opening an element (4fdda779 jsx-code.ts:206-234).

use resolve_jsx_tokens::Frame;
use resolve_jsx_tokens::is_space;
use crate::jsx_lexer::JsxLexer;
use resolve_jsx_tokens::Mode;
use resolve_jsx_tokens::name_end;
use resolve_jsx_tokens::skip_space;

/// How far `<Select<Option> …>`'s type arguments are read for their closing `>` (jsx-code.ts:222).
const TYPE_ARGUMENTS_REACH: usize = 1000;

impl JsxLexer {
    /// Open the element whose `<` is at `lt`. False when it cannot be one.
    pub fn open_element(&mut self, lt: usize) -> bool {
        if self.c(lt + 1) == 62 {
            self.stack.push(Frame::new(Mode::Children, (lt + 1, lt + 1)));
            self.i = lt + 2;
            return true;
        }
        let mut k = name_end(&self.src, lt + 1);
        let name = (lt + 1, k);
        // `<Entry extends BaseEntity>(…) =>`: a generic arrow function's type parameters.
        let next = skip_space(&self.src, k);
        if next > k
            && self.src[next..].starts_with(&['e', 'x', 't', 'e', 'n', 'd', 's'])
            && is_space(self.c(next + 7))
        {
            return false;
        }
        if self.c(k) == 60 {
            // `<Select<Option> …>`: the element's type arguments.
            let mut depth: i64 = 0;
            let limit = self.n.min(k + TYPE_ARGUMENTS_REACH);
            while k < limit {
                match self.c(k) {
                    60 => depth += 1,
                    62 => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                k += 1;
            }
            if depth != 0 {
                return false;
            }
            k += 1;
        }
        self.stack.push(Frame::new(Mode::Tag, name));
        self.i = k;
        true
    }
}
