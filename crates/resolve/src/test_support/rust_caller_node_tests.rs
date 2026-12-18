// codechi:test zit
use super::RustCaller;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_fixture_line_selects_its_declaration() {
    let p = RustCaller::new();
    let n = p.node("src/util.rs", 1);
    assert_eq!((n.name.as_str(), n.start_line), ("take", 1));
}
