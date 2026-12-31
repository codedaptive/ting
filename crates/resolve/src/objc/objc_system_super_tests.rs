// codechi:test zut
use super::objc_system_super::objc_system_super;

#[test]
fn uikit_and_appkit_classes_have_their_superclass() {
    assert_eq!(objc_system_super("UIImageView"), Some("UIView"));
    assert_eq!(objc_system_super("UIView"), Some("UIResponder"));
    assert_eq!(objc_system_super("NSTableView"), Some("NSControl"));
    assert_eq!(objc_system_super("MyView"), None);
}
