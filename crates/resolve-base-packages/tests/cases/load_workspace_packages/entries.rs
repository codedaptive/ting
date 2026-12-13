use super::*;

#[test]
fn a_members_manifest_entries_are_read_main_fields_and_exports() {
    let manifest = json!({
        "name": "@acme/core", "main": "./src/index.ts", "module": "./src/index.ts", "types": "../escape.d.ts",
        "exports": {".": {"types": "./dist/index.d.ts", "import": "./src/index.ts"}, "./utils": "./src/utils.ts", "./x": null},
    });
    let ctx = workspace(&[
        ("pnpm-workspace.yaml", pnpm(&["packages/*"])),
        ("packages/core/package.json", manifest.to_string()),
    ]);
    let entries = load_workspace_packages(&ctx).unwrap().entries_by_dir["packages/core"].clone();
    let dot = (
        ".".to_string(),
        vec![
            "packages/core/src/index.ts".to_string(),
            "packages/core/dist/index.d.ts".to_string(),
        ],
    );
    let utils = (
        "./utils".to_string(),
        vec!["packages/core/src/utils.ts".to_string()],
    );
    assert_eq!(
        entries.exports,
        Some(vec![dot, utils, ("./x".to_string(), vec![])])
    );
    assert_eq!(
        entries.main,
        Some(vec!["packages/core/src/index.ts".to_string()])
    );
}

#[test]
fn a_string_exports_is_the_dot_entry_and_a_bare_manifest_has_no_entries() {
    let ctx = workspace(&[
        ("pnpm-workspace.yaml", pnpm(&["packages/*"])),
        (
            "packages/a/package.json",
            json!({"name": "a", "exports": "./src/a.ts"}).to_string(),
        ),
        ("packages/b/package.json", pkg("b")),
    ]);
    let ws = load_workspace_packages(&ctx).unwrap();
    let expected = PackageEntries {
        exports: Some(vec![(".".into(), vec!["packages/a/src/a.ts".into()])]),
        main: None,
    };
    assert_eq!(ws.entries_by_dir["packages/a"], expected);
    assert!(!ws.entries_by_dir.contains_key("packages/b"));
}
