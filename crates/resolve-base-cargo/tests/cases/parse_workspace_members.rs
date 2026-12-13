use resolve_base_cargo::parse_workspace_members;

#[test]
fn members_are_read_from_the_workspace_section_alone() {
    let toml = "[workspace]\nmembers = [\"app\", \"crates/*\"]\n\n[workspace.dependencies]\nmembers = [\"no\"]\n";
    assert_eq!(parse_workspace_members(toml), ["app", "crates/*"]);
    assert!(parse_workspace_members("[package]\nname = \"a\"\n").is_empty());
}

#[test]
fn quoted_brackets_do_not_end_the_array_and_incomplete_arrays_give_no_members() {
    let valid = "[workspace]\nmembers = [\n  'a[12]', \"other\", ''\n]\n";
    assert_eq!(parse_workspace_members(valid), ["a[12]", "other"]);
    for invalid in ["members = 'lib'", "members = ['lib'", "other = ['lib']"] {
        assert!(parse_workspace_members(&format!("[workspace]\n{invalid}")).is_empty());
    }
}
