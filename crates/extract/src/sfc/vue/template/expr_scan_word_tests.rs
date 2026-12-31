// codechi:test zit
use std::collections::HashSet;

use super::{ExprScan, PrevToken};

fn scan<'a>(s: &'a [u8], outer: &'a dyn Fn(&str) -> bool, prev: PrevToken) -> ExprScan<'a> {
    ExprScan {
        s,
        start: 0,
        end: s.len(),
        outer,
        params: HashSet::new(),
        found: Vec::new(),
        parens: Vec::new(),
        last_group: None,
        last_ident: None,
        function_pending: false,
        prev,
    }
}

#[test]
fn a_called_path_is_a_call_and_opens_a_paren() {
    let none = |_: &str| false;
    let mut st = scan(b"a . b ?. c (1)", &none, PrevToken::Start);
    assert_eq!(st.word(0), 12);
    assert_eq!(st.found[0].0.name, "a.b.c");
    assert_eq!((st.parens.len(), st.prev), (1, PrevToken::Start));
}

#[test]
fn an_uncalled_word_is_an_operand_and_the_last_identifier() {
    let none = |_: &str| false;
    let mut st = scan(b"item + 1", &none, PrevToken::Start);
    assert_eq!(st.word(0), 4);
    assert_eq!((st.prev, st.last_ident.as_deref()), (PrevToken::Operand, Some("item")));
    let mut st = scan(b"a.b + 1", &none, PrevToken::Start);
    st.word(0);
    assert_eq!(st.last_ident, None, "a path is no parameter");
}

#[test]
fn keywords_member_tails_and_declared_names() {
    let none = |_: &str| false;
    let mut st = scan(b"function", &none, PrevToken::Start);
    assert_eq!((st.word(0), st.prev, st.function_pending), (8, PrevToken::Decl, true));
    let mut st = scan(b"go()", &none, PrevToken::Dot);
    assert_eq!((st.word(0), st.prev), (2, PrevToken::Operand));
    assert!(st.found.is_empty());
    let mut st = scan(b"go()", &none, PrevToken::Decl);
    st.word(0);
    assert!(st.found.is_empty());
    let mut st = scan(b"this", &none, PrevToken::Start);
    st.word(0);
    assert_eq!(st.prev, PrevToken::Operand);
}
