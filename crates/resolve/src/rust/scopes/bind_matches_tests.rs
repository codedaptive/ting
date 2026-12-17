// codechi:test zit
use std::collections::HashMap;

use super::bind_matches::bind_matches;
use super::read_rust_scopes::read_rust_scopes;

#[test]
fn each_arm_binds_from_its_guard_through_its_body() {
    let code = "fn f() { match cmd { Cmd::A(x) if x > 1 => x, Cmd::B { y } => { y } } }";
    let s = read_rust_scopes(code);
    let mut out = HashMap::new();
    bind_matches(&s, &mut out);
    let x = &out["x"][0];
    assert_eq!(&code[x.from..x.to], "if x > 1 => x");
    assert_eq!(x.scrutinee.as_deref(), Some("cmd"));
    assert_eq!(x.site.as_ref().map(|s| s.path.as_str()), Some("Cmd::A"));
    let y = &out["y"][0];
    assert_eq!(y.site.as_ref().and_then(|s| s.field.as_deref()), Some("y"));
}
