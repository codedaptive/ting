// codechi:test zut
use super::use_statements::use_statements;

#[test]
fn each_use_with_its_match_start_keyword_and_tree() {
    let text = "use crate::a;\nfn f() { use super::{b, c}; }\npub use d::*;";
    assert_eq!(
        use_statements(text),
        [(0, 0, "crate::a"), (22, 23, "super::{b, c}"), (47, 48, "d::*")]
    );
}

#[test]
fn a_use_glued_to_a_word_or_to_the_last_semicolon_is_no_statement() {
    assert!(use_statements("reuse x; fuse y;").is_empty());
    assert_eq!(use_statements("use a;use b; use c;").len(), 2);
    assert!(use_statements("use;").is_empty());
}
