// codechi:test rit
//! `derive_project_name_tokens`: the fork's `__tests__/context-ranking.test.ts` (project-name tokens).

use std::collections::HashSet;

use ::shared::test_repo::TempDir;
use crate::search::scoring::derive_project_name_tokens;

#[test]
fn derives_the_project_name_from_go_mod_and_package_json() {
    let dir = TempDir::new("projname");
    std::fs::write(
        dir.join("go.mod"),
        "module example.com/SuperBizAgent\n\ngo 1.21\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("package.json"),
        r#"{"name":"@acme/superbizagent-web"}"#,
    )
    .unwrap();
    let tokens = derive_project_name_tokens(&dir.path);
    assert!(tokens.contains("superbizagent"));
    assert!(tokens.contains("superbizagentweb"));
}

#[test]
fn skips_short_names_and_unreadable_manifests() {
    let dir = TempDir::new("projname");
    let root = dir.join("api");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("go.mod"), "go 1.21\n").unwrap();
    std::fs::write(root.join("package.json"), "{ not json").unwrap();
    assert_eq!(derive_project_name_tokens(&root), HashSet::new());
}

#[test]
fn uses_the_resolved_root_directory_name() {
    let dir = TempDir::new("projname");
    let root = dir.join("MyProject");
    std::fs::create_dir_all(root.join("sub")).unwrap();
    let tokens = derive_project_name_tokens(&root.join("sub").join(".."));
    assert_eq!(tokens, HashSet::from(["myproject".to_string()]));
}

#[test]
fn reads_a_module_line_after_leading_whitespace_on_any_line() {
    let dir = TempDir::new("projname");
    let root = dir.join("x");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("go.mod"),
        "// header\r  module github.com/org/LongName\r",
    )
    .unwrap();
    std::fs::write(root.join("package.json"), r#"{"name": 42}"#).unwrap();
    assert_eq!(
        derive_project_name_tokens(&root),
        HashSet::from(["longname".to_string()])
    );
}
