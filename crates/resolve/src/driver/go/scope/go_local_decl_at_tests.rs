// codechi:test zit
use super::{blank_go_code, go_local_decl_at, read_go_scopes};

#[test]
fn the_declaration_bound_at_an_offset() {
    // Fork name-matcher.ts:3365-3372. Line 2 starts at 11, line 3 at 19; `x` is declared at 12.
    let index = read_go_scopes(&blank_go_code("func f() {\n x := 1\n use(x)\n}\n"));
    let rows = [("x", 24, Some(12)), ("x", 13, None), ("x", 40, None), ("y", 24, None)];
    for (name, at, want) in rows {
        assert_eq!(go_local_decl_at(&index, name, at).map(|d| d.at), want, "{name} at {at}");
    }
}
