use super::*;

#[test]
fn does_not_take_installed_hidden_or_test_fixture_packages_unless_a_glob_names_them() {
    let ctx = workspace(&[
        (
            "package.json",
            json!({"name": "root", "workspaces": ["packages/**", "e2e/tests/*"]}).to_string(),
        ),
        ("packages/core/package.json", pkg("core")),
        (
            "packages/core/test/fixtures/react/package.json",
            pkg("react"),
        ),
        (
            "packages/core/node_modules/lodash/package.json",
            pkg("lodash"),
        ),
        ("packages/.cache/stale/package.json", pkg("stale")),
        ("e2e/tests/smoke/package.json", pkg("smoke")),
    ]);
    assert_eq!(
        members(&ctx),
        ["core -> packages/core", "smoke -> e2e/tests/smoke"]
    );
}

#[test]
fn keeps_the_member_nearest_the_root_when_a_deeper_copy_declares_its_name() {
    let ctx = workspace(&[
        ("package.json", pkg("root")),
        ("pnpm-workspace.yaml", pnpm(&["packages/**"])),
        ("packages/a-build/core/package.json", pkg("@acme/core")),
        ("packages/core/package.json", pkg("@acme/core")),
    ]);
    assert_eq!(members(&ctx), ["@acme/core -> packages/core"]);
}

#[test]
fn a_yarn_object_form_and_a_project_with_no_workspace() {
    let ctx = workspace(&[
        (
            "package.json",
            json!({"name": "root", "workspaces": {"packages": ["pkgs/*"]}}).to_string(),
        ),
        ("pkgs/a/package.json", pkg("a")),
    ]);
    assert_eq!(members(&ctx), ["a -> pkgs/a"]);
    assert!(load_workspace_packages(&workspace(&[("package.json", pkg("solo"))])).is_none());
}

#[test]
fn ohpm_file_dependencies_are_members_with_their_entry_and_ambiguous_names_are_dropped() {
    let manifest = |deps: serde_json::Value| json!({"name": "m", "dependencies": deps}).to_string();
    let ctx = workspace(&[
        (
            "entry/oh-package.json5",
            manifest(
                json!({"data": "file:../core/data", "common": "file:../common-a", "@ohos/axios": "^2.0.0"}),
            ),
        ),
        (
            "other/oh-package.json5",
            manifest(json!({"common": "file:../common-b"})),
        ),
        (
            "core/data/oh-package.json5",
            json!({"name": "data", "main": "Index.ets"}).to_string(),
        ),
    ]);
    let ws = load_workspace_packages(&ctx).unwrap();
    assert_eq!(
        ws.by_name.get("data").map(String::as_str),
        Some("core/data")
    );
    assert_eq!(
        ws.entry_by_name.get("data").map(String::as_str),
        Some("core/data/Index.ets")
    );
    assert!(!ws.by_name.contains_key("common") && !ws.by_name.contains_key("@ohos/axios"));
}

#[test]
fn a_root_path_dependency_is_a_package_and_another_manifests_is_scoped() {
    let ctx = workspace(&[
        ("package.json", json!({"name": "r", "dependencies": {"acme-shared": "file:./common", "left-pad": "^1.0.0"}}).to_string()),
        ("common/package.json", pkg("acme-shared")),
        ("apps/web/package.json", json!({"name": "w", "dependencies": {"stub": "link:../../fixtures/stub"}}).to_string()),
        ("fixtures/stub/package.json", pkg("stub")),
    ]);
    let ws = load_workspace_packages(&ctx).unwrap();
    assert_eq!(
        ws.by_name.get("acme-shared").map(String::as_str),
        Some("common")
    );
    assert!(!ws.by_name.contains_key("stub"));
    assert_eq!(ws.scoped_by_name["apps/web"]["stub"], "fixtures/stub");
}

#[test]
fn a_path_dependency_that_is_not_a_project_directory_maps_nothing() {
    let deps = json!({"tar": "file:./x.tgz", "up": "file:../outside", "nm": "file:./node_modules/pkg", "self": "file:."});
    let ctx = workspace(&[
        (
            "package.json",
            json!({"name": "r", "dependencies": deps}).to_string(),
        ),
        ("x.tgz", String::new()),
        ("node_modules/pkg/index.js", String::new()),
    ]);
    assert!(load_workspace_packages(&ctx).is_none());
}
