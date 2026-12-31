// codechi:test zut
use super::parse_tool_allowlist;

fn names(items: &[&str]) -> Option<Vec<String>> {
    Some(items.iter().map(|s| s.to_string()).collect())
}

#[test]
fn splits_on_commas_and_trims_each_name() {
    assert_eq!(
        parse_tool_allowlist(" explore , search "),
        names(&["explore", "search"])
    );
    assert_eq!(
        parse_tool_allowlist("explore,impact"),
        names(&["explore", "impact"])
    );
}

#[test]
fn a_prefixed_entry_is_kept_as_written() {
    assert_eq!(
        parse_tool_allowlist("team_explore"),
        names(&["team_explore"])
    );
}

#[test]
fn empty_entries_are_dropped_and_nothing_left_is_no_allowlist() {
    assert_eq!(parse_tool_allowlist("node,,"), names(&["node"]));
    assert_eq!(parse_tool_allowlist(""), None);
    assert_eq!(parse_tool_allowlist("   "), None);
    assert_eq!(parse_tool_allowlist(","), None);
}
