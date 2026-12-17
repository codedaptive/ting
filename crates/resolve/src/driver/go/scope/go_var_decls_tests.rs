// codechi:test zit
use super::{go_var_decls, GoDecl};
use std::collections::HashMap;

fn decls(code: &str) -> HashMap<String, Vec<GoDecl>> {
    let mut decls = HashMap::new();
    go_var_decls(code, &mut decls);
    decls
}

#[test]
fn a_var_and_a_const_each_declare_their_spec() {
    // Fork name-matcher.ts:3502-3504.
    let found = decls("var x int\nconst y = 2\n");
    assert_eq!(found["x"][0].type_.as_deref(), Some("int"));
    assert_eq!(found["y"][0].at, 16);
    assert_eq!(found["y"][0].type_, None);
}

#[test]
fn a_group_declares_one_spec_per_line_outside_value_brackets() {
    // Fork name-matcher.ts:3505-3513.
    let found = decls("var (\n\ta int\n\tb = []string{\n\t\tc,\n\t}\n)\n");
    assert_eq!(found["a"][0].type_.as_deref(), Some("int"));
    assert!(found.contains_key("b"));
    assert!(!found.contains_key("c"));
}

#[test]
fn the_keyword_must_stand_alone() {
    assert!(decls("myvar x int\nx.var y int\n").is_empty());
}
