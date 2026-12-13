//! `ExprScan::word`: the identifier branch of the fork's `scanExpression` (`src/extraction/vue-template-calls.ts`).

use super::{ident_end, is_ident_start, skip_ws, ExprScan, OpenParen, PrevToken, VueTemplateCall};
use super::{JS_KEYWORDS, TEMPLATE_GLOBALS, VALUE_KEYWORDS};

impl ExprScan<'_> {
    /// Reads the word starting at `i` and returns where the scan goes on. A member tail after `.` or a declared
    /// name is passed over; a keyword sets what follows (`new`, `function`, `class`, a value keyword). Any other
    /// word roots a member path (`a.b.c`, `a?.b`, `a!.b`); called (`path(` or `path?.(`), it is a call, named by
    /// the joined path, unless after `new` or rooted at a `$` helper, a template global or a local name. A word
    /// is read as the fork reads it: units past `end` are looked at where the fork looks at them.
    pub(crate) fn word(&mut self, i: usize) -> usize {
        let (s, end) = (self.s, self.end);
        let w_end = ident_end(s, i, end);
        let word = String::from_utf8_lossy(&s[i..w_end]).into_owned();
        if self.prev == PrevToken::Dot {
            // A member tail of something that is not a plain path: `a().b`, `x[0].y`.
            self.prev = PrevToken::Operand;
            self.last_ident = None;
            return w_end;
        }
        if JS_KEYWORDS.contains(&word.as_str()) {
            self.last_ident = None;
            self.prev = match word.as_str() {
                "new" => PrevToken::New,
                "function" | "class" => {
                    self.function_pending |= word == "function";
                    PrevToken::Decl
                }
                w if VALUE_KEYWORDS.contains(&w) => PrevToken::Operand,
                _ => PrevToken::Start,
            };
            return w_end;
        }
        if self.prev == PrevToken::Decl {
            self.prev = PrevToken::Operand;
            return w_end;
        }
        let mut segments = vec![word.clone()];
        let mut p = w_end;
        loop {
            let mut q = skip_ws(s, p, end);
            if s.get(q) == Some(&b'!') && s.get(q + 1) == Some(&b'.') {
                q += 1;
            }
            let r = if s.get(q) == Some(&b'.') && s.get(q + 1) != Some(&b'.') {
                skip_ws(s, q + 1, end)
            } else if s.get(q) == Some(&b'?')
                && s.get(q + 1) == Some(&b'.')
                && !s.get(q + 2).is_some_and(u8::is_ascii_digit)
            {
                skip_ws(s, q + 2, end)
            } else {
                break;
            };
            if !is_ident_start(s.get(r)) {
                break;
            }
            let seg_end = ident_end(s, r, end);
            segments.push(String::from_utf8_lossy(&s[r..seg_end]).into_owned());
            p = seg_end;
        }
        let mut q = skip_ws(s, p, end);
        if s.get(q) == Some(&b'?') && s.get(q + 1) == Some(&b'.') && s.get(skip_ws(s, q + 2, end)) == Some(&b'(') {
            q = skip_ws(s, q + 2, end);
        }
        if s.get(q) == Some(&b'(') {
            let root = segments[0].as_str();
            let local = self.params.contains(root) || (self.outer)(root);
            let mut call = None;
            if self.prev != PrevToken::New && !root.starts_with('$') && !TEMPLATE_GLOBALS.contains(&root) && !local {
                self.found.push((VueTemplateCall { name: segments.join("."), offset: i }, false));
                call = Some(self.found.len() - 1);
            }
            self.parens.push(OpenParen { open: q, call, params: false });
            self.prev = PrevToken::Start;
            self.last_ident = None;
            return q + 1;
        }
        self.prev = PrevToken::Operand;
        self.last_ident = (segments.len() == 1).then_some(word);
        p
    }
}
