use super::*;

#[test]
fn zut_resolved_go_module_path_edit_changes_nested_key() {
    let before = resolved_module_config_snapshot(&go_fixture("module example.com/app/tools\n\ngo 1.21\n"), None);
    let after = resolved_module_config_snapshot(&go_fixture("module example.com/app/tools/v2\n\ngo 1.21\n"), Some(&before));
    assert_eq!(changed_module_configs(Some(&before), &after), ["tools/go.mod"]);
    assert_eq!(parse_module_config_snapshot(Some(&after)).get("tools/go.mod").map(String::as_str), Some("aa744be6232f6230"));
}

#[test]
fn zut_resolved_go_root_is_absent_when_no_go_mod_exists() {
    let snapshot = resolved_module_config_snapshot(&MemoryContext::default(), None);
    assert_eq!(parse_module_config_snapshot(Some(&snapshot)).get("go.mod").map(String::as_str), Some("absent"));
}

#[test]
fn zut_resolved_go_module_under_testdata_is_keyed() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("testdata/m/go.mod", "module example.com/testdata\n");
    ctx.add_file("testdata/m/a.go", "package m\n");
    let snapshot = resolved_module_config_snapshot(&ctx, None);
    assert_eq!(parse_module_config_snapshot(Some(&snapshot)).get("testdata/m/go.mod").map(String::as_str), Some("c1d7c2409f8e9a9a"));
}

#[test]
fn zut_resolved_go_root_without_module_directive_hashes_empty() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "go 1.21\n");
    let snapshot = resolved_module_config_snapshot(&ctx, None);
    assert_eq!(parse_module_config_snapshot(Some(&snapshot)).get("go.mod").map(String::as_str), Some("e3b0c44298fc1c14"));
}
