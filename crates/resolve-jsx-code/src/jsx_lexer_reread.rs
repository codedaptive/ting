//! The lexer's way back from an element that failed to read (4fdda779 jsx-code.ts:188-204).

use crate::jsx_lexer::JsxLexer;
use resolve_jsx_tokens::MAX_REREADS;

impl JsxLexer {
    /// Undo back to the innermost element still open among code and read its `<` again as an operator. False when
    /// there is none, or too many have failed: the file is then read as it is.
    pub(crate) fn reread(&mut self) -> bool {
        let Some(root) = self.roots.pop() else {
            return false;
        };
        self.rereads += 1;
        if self.rereads > MAX_REREADS {
            return false;
        }
        self.stack.truncate(root.depth);
        self.blanks.truncate(root.blanks);
        self.operators.retain(|&k| k <= root.at);
        self.operators.insert(root.at);
        self.i = root.at;
        self.expr_end = false;
        self.after_dot = false;
        true
    }
}
