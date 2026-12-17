// codechi:test zit
use super::{add_go_decl, GoDecl, GoDeclKind};
use std::collections::HashMap;

fn local(at: usize) -> GoDecl {
    GoDecl { at, kind: GoDeclKind::Local, body: None, type_: None, from: None, callee: None, value: None }
}

#[test]
fn appends_in_order_and_skips_the_blank_identifier() {
    // Fork name-matcher.ts:3444-3449.
    let mut decls = HashMap::new();
    add_go_decl(&mut decls, "x", local(3));
    add_go_decl(&mut decls, "_", local(5));
    add_go_decl(&mut decls, "x", local(9));
    let ats: Vec<usize> = decls["x"].iter().map(|d| d.at).collect();
    assert_eq!(ats, vec![3, 9]);
    assert!(!decls.contains_key("_"));
}
