// codechi:test zut
use super::*;
#[test]
fn type_keys_and_literal_keys_remain_distinct() {
    assert_eq!(
        derive_boundary_key("typed-bus", ".Send(new CreateCmd").unwrap(),
        Some(("CreateCmd".into(), true))
    );
    assert_eq!(
        derive_boundary_key("computed-call", "t['save'](").unwrap(),
        Some(("save".into(), false))
    );
    assert_eq!(
        derive_boundary_key("computed-call", "t[action.kind](").unwrap(),
        None
    );
    assert_eq!(
        derive_boundary_key("selector", "#selector(Foo.handleSave").unwrap(),
        Some(("handleSave".into(), false))
    );
}
