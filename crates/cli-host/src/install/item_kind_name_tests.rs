// codechi:test zut
use super::item_kind::ItemKind;

#[test]
fn zut_names_are_the_manifest_kinds() {
    assert_eq!(ItemKind::ALL.map(ItemKind::name), ["binary", "link", "dir", "skill", "mcp", "service"]);
}
