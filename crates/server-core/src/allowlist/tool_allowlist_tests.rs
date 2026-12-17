// codechi:test zit
use super::ToolAllowlist;

#[test]
fn the_default_is_an_untold_session_with_no_allowlist() {
    let d = ToolAllowlist::default();
    assert_eq!(d.names, None);
    assert!(!d.told);
}
