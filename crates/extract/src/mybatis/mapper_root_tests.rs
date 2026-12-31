// codechi:test zut
use super::MapperRoot;

#[test]
fn holds_the_namespace_dialect_and_body() {
    let root = MapperRoot { namespace: "a.B".to_string(), ibatis: false, body_start: 3, body_end: 9 };
    assert_eq!(root.clone(), root);
    assert_eq!(root.body_end - root.body_start, 6);
}
