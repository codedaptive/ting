// codechi:test zit
use std::collections::HashMap;

use super::bind_fors::bind_fors;
use super::read_rust_scopes::read_rust_scopes;

#[test]
fn a_for_pattern_binds_in_the_loop_body_with_what_it_iterates() {
    let code = "fn f() { for (i, item) in list.iter() { item; } }";
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_fors(&s, &mut out);
    let item = &out["item"][0];
    assert_eq!(&code[item.from..=item.to], "{ item; }");
    assert_eq!(item.scrutinee.as_deref(), Some("list.iter()"));
    assert!(out.contains_key("i"));
}

#[test]
fn an_impl_for_and_a_higher_ranked_bound_bind_nothing() {
    let code = "impl Tr for S { fn f<F>() where F: for<'a> Fn(&'a u8) {} }";
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_fors(&s, &mut out);
    assert!(out.is_empty());
}
