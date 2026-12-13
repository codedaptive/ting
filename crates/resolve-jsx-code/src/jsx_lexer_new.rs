//! A lexer at the start of a file, inside the file's own code frame (4fdda779 jsx-code.ts:137-155).

use std::collections::BTreeSet;

use resolve_jsx_tokens::Frame;
use crate::jsx_lexer::JsxLexer;
use resolve_jsx_tokens::Mode;

impl JsxLexer {
    pub fn new(src: &str) -> Self {
        let src: Vec<char> = src.chars().collect();
        JsxLexer {
            n: src.len(),
            src,
            blanks: Vec::new(),
            stack: vec![Frame::new(Mode::Code, (0, 0))],
            roots: Vec::new(),
            operators: BTreeSet::new(),
            i: 0,
            expr_end: false,
            after_dot: false,
            rereads: 0,
        }
    }
}
