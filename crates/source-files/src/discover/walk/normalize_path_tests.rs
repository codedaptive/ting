// codechi:test zut
use crate::discover::normalize_path;

#[test]
fn turns_backslashes_into_slashes() {
    assert_eq!(normalize_path("gui\\node_modules\\foo"), "gui/node_modules/foo");
    assert_eq!(normalize_path("src/components/Button.tsx"), "src/components/Button.tsx");
    assert_eq!(normalize_path(""), "");
}
