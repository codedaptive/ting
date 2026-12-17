// codechi:test zut
use super::parse_workspace_members::parse_workspace_members;

#[test]
fn members_are_read_from_the_workspace_section_alone() {
    let toml = "[workspace]\nmembers = [\"app\", \"crates/*\"]\n\n[workspace.dependencies]\nmembers = [\"no\"]\n";
    assert_eq!(parse_workspace_members(toml), ["app", "crates/*"]);
    assert!(parse_workspace_members("[package]\nname = \"a\"\n").is_empty());
}
