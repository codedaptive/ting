// codechi:test zit
use super::ToolAllowlist;

#[test]
fn an_untold_session_reads_the_process_value() {
    let u = ToolAllowlist::untold(Some("search"));
    assert!(!u.told);
    assert_eq!(u.names, Some(vec!["search".to_string()]));
    assert_eq!(ToolAllowlist::untold(None).names, None);
    assert_eq!(ToolAllowlist::untold(Some("  ")).names, None);
}
