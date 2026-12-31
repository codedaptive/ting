// codechi:test zut
use super::nav_command_form;

#[test]
fn zut_each_navigation_command_has_its_positional_limit_and_failure_prefix() {
    for (command, form) in [
        ("node", Some((1, "Node lookup failed"))),
        ("files", Some((0, "Failed to list files"))),
        ("query", Some((1, "Search failed"))),
        ("callers", Some((1, "callers failed"))),
        ("callees", Some((1, "callees failed"))),
        ("impact", Some((1, "impact failed"))),
        ("implementations", Some((1, "implementations failed"))),
        ("cycles", Some((1, "cycles failed"))),
        ("explore", None),
    ] {
        assert_eq!(nav_command_form(command).map(|(_, limit, failure)| (limit, failure)), form, "{command}");
    }
}
