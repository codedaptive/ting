// codechi:test zit
use super::{go_scopes_of, read_go_scopes};
use std::rc::Rc;

fn ranges(code: &str, name: &str) -> Vec<(usize, usize)> {
    go_scopes_of(&read_go_scopes(code), name).iter().map(|s| (s.0, s.1)).collect()
}

#[test]
fn a_parameter_binds_in_its_body() {
    // Fork name-matcher.ts:3688-3691.
    assert_eq!(ranges("func f(p int) {\n}\n", "p"), vec![(14, 16)]);
}

#[test]
fn a_local_binds_from_its_statement_end_to_its_block_end() {
    // Fork name-matcher.ts:3700-3713.
    assert_eq!(ranges("func f() {\n x := 1\n}\n", "x"), vec![(18, 19)]);
}

#[test]
fn a_local_in_a_case_clause_ends_at_the_next_clause() {
    // Fork name-matcher.ts:3702-3709.
    assert_eq!(ranges("switch {\ncase true:\n x := 1\n use(x)\ncase false:\n}\n", "x"), vec![(27, 35)]);
}

#[test]
fn a_header_name_binds_in_its_statement_blocks() {
    // Fork name-matcher.ts:3696-3699.
    assert_eq!(ranges("func f() {\nif a := 1; a {\n}\n}\n", "a"), vec![(24, 26)]);
}

#[test]
fn a_package_level_name_binds_nothing() {
    // Fork name-matcher.ts:3693-3695.
    assert_eq!(ranges("var x int\n", "x"), Vec::<(usize, usize)>::new());
}

#[test]
fn a_name_is_read_once() {
    let index = read_go_scopes("func f(p int) {\n}\n");
    assert!(Rc::ptr_eq(&go_scopes_of(&index, "p"), &go_scopes_of(&index, "p")));
}
