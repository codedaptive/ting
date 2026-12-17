// codechi:test zit
use super::RustCaller;

#[test]
fn a_fixture_name_selects_its_declaration() {
    let p = RustCaller::new();
    let n = p.named("src/models.rs", "Mode");
    assert_eq!(n.qualified_name, "Mode");
    assert_eq!(n.file_path, "src/models.rs");
}
