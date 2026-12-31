// codechi:test rit
use super::ServeOptions;

#[test]
fn the_default_is_no_path_no_mcp_no_focus() {
    let o = ServeOptions::default();
    assert_eq!(o.path, None);
    assert!(!o.mcp && !o.no_watch);
    assert!(o.focus.is_empty());
}
