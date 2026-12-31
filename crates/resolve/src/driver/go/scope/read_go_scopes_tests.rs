// codechi:test zit
use super::{read_go_scopes, GoDeclKind};
use std::collections::HashMap;

#[test]
fn records_lines_braces_and_their_blocks() {
    // Fork name-matcher.ts:3426-3442.
    let index = read_go_scopes("a{\nb}");
    assert_eq!(index.line_starts, vec![0, 3]);
    assert_eq!(index.events, vec![1, 4]);
    assert_eq!(index.open, vec![Some(1), None]);
    assert_eq!(index.close, HashMap::from([(1, 4)]));
}

#[test]
fn an_unmatched_brace_closes_nothing() {
    let index = read_go_scopes("}{");
    assert_eq!(index.open, vec![None, Some(1)]);
    assert!(index.close.is_empty());
}

#[test]
fn reads_all_three_kinds_of_declaration() {
    // Fork name-matcher.ts:3450-3526.
    let index = read_go_scopes("func f(p int) {\n var v int\n s := 1\n}\n");
    assert_eq!(index.decls["p"][0].kind, GoDeclKind::Param);
    assert_eq!(index.decls["v"][0].kind, GoDeclKind::Local);
    assert_eq!(index.decls["s"][0].kind, GoDeclKind::Local);
}
