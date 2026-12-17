// codechi:test zit
use super::ToolAllowlist;

#[test]
fn a_told_list_is_parsed_and_a_blank_one_is_no_allowlist() {
    let t = ToolAllowlist::told("explore, node");
    assert!(t.told);
    assert_eq!(
        t.names,
        Some(vec!["explore".to_string(), "node".to_string()])
    );
    let none = ToolAllowlist::told("");
    assert!(none.told);
    assert_eq!(none.names, None);
}
