// codechi:test zit
use std::collections::HashSet;

use super::{ExprScan, OpenParen, PrevToken, VueTemplateCall};

fn scan<'a>(s: &'a [u8], outer: &'a dyn Fn(&str) -> bool) -> ExprScan<'a> {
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
        prev: PrevToken::Start,
    }
}

#[test]
fn a_close_paren_followed_by_a_brace_drops_its_call() {
    let none = |_: &str| false;
    let mut st = scan(b"f(v) { }", &none);
    st.found.push((VueTemplateCall { name: "f".into(), offset: 0 }, false));
    st.parens.push(OpenParen { open: 1, call: Some(0), params: false });
    assert_eq!(st.punct(3), 4);
    assert!(st.found[0].1);
    assert_eq!((st.last_group, st.prev), (Some((1, 3)), PrevToken::Operand));
}

#[test]
fn an_arrow_binds_the_last_identifier_or_the_group_before_it() {
    let none = |_: &str| false;
    let mut st = scan(b"x => 1", &none);
    st.last_ident = Some("x".into());
    assert_eq!(st.punct(2), 4);
    assert!(st.params.contains("x"));
    let mut st = scan(b"(a, b) => 1", &none);
    st.last_group = Some((0, 5));
    st.punct(7);
    assert!(st.params.contains("a") && st.params.contains("b"));
}

#[test]
fn dots_spreads_and_other_punctuation() {
    let none = |_: &str| false;
    let mut st = scan(b"...a", &none);
    assert_eq!((st.punct(0), st.prev), (3, PrevToken::Start));
    let mut st = scan(b"?.b", &none);
    assert_eq!((st.punct(0), st.prev), (2, PrevToken::Dot));
    let mut st = scan(b"?.5", &none);
    assert_eq!((st.punct(0), st.prev), (1, PrevToken::Start), "`?.` before a digit is a conditional");
    let mut st = scan(b"]", &none);
    assert_eq!((st.punct(0), st.prev), (1, PrevToken::Operand));
}
