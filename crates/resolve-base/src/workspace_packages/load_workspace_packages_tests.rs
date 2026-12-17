// codechi:test zit
//! Port of workspace-nested-globs.test.ts (the loader cases) and the manifest-entry reading of
//! workspace-package-entries.test.ts: members by glob, negation, nesting, path dependencies, declared entries.

use serde_json::json;

use super::{load_workspace_packages, PackageEntries};
use crate::context::MemoryContext;
use crate::test_support::disk_context;

fn pkg(name: &str) -> String {
    json!({ "name": name }).to_string()
}

fn pnpm(globs: &[&str]) -> String {
    let items: Vec<String> = globs.iter().map(|g| format!("  - '{g}'")).collect();
    format!("packages:\n{}\n", items.join("\n"))
}

fn workspace(files: &[(&str, String)]) -> MemoryContext {
    disk_context(files)
}

fn members(ctx: &MemoryContext) -> Vec<String> {
    let ws = load_workspace_packages(ctx);
    ws.map(|w| {
        w.by_name
            .iter()
            .map(|(n, d)| format!("{n} -> {d}"))
            .collect()
    })
    .unwrap_or_default()
}

#[test]
fn reaches_pnpms_nested_members_through_packages_globstar_star() {
    let ctx = workspace(&[
        ("package.json", pkg("root")),
        ("pnpm-workspace.yaml", pnpm(&["apps/*", "packages/**/*"])),
        ("apps/web/package.json", pkg("@acme/web")),
        ("packages/cli/package.json", pkg("@acme/cli")),
        ("packages/internal/utils/package.json", pkg("@acme/utils")),
        ("packages/internal/ui/package.json", pkg("@acme/ui")),
        ("packages/internal/AGENTS.md", "# not a package\n".into()),
    ]);
    assert_eq!(
        members(&ctx),
        [
            "@acme/cli -> packages/cli",
            "@acme/ui -> packages/internal/ui",
            "@acme/utils -> packages/internal/utils",
            "@acme/web -> apps/web"
        ]
    );
}

#[test]
fn reaches_npms_nested_members_and_a_lone_globstar_counts_the_folder_itself() {
    let ctx = workspace(&[
        (
            "package.json",
            json!({"name": "root", "workspaces": ["libs/**/*", "tools/**"]}).to_string(),
        ),
        ("libs/common/package.json", pkg("@bw/common")),
        (
            "libs/tools/generator/core/package.json",
            pkg("@bw/generator-core"),
        ),
        ("tools/package.json", pkg("@bw/tools")),
        ("tools/lint/package.json", pkg("@bw/lint")),
    ]);
    assert_eq!(
        members(&ctx),
        [
            "@bw/common -> libs/common",
            "@bw/generator-core -> libs/tools/generator/core",
            "@bw/lint -> tools/lint",
            "@bw/tools -> tools"
        ]
    );
}

#[test]
fn matches_part_of_a_folder_name_a_choice_of_names_and_folders_below_the_wildcard() {
    let ctx = workspace(&[
        (
            "package.json",
            json!({"name": "root", "workspaces": ["packages/plugin-*", "{apps,sites}/*/web"]})
                .to_string(),
        ),
        ("packages/plugin-a/package.json", pkg("plugin-a")),
        ("packages/core/package.json", pkg("core")),
        ("apps/shop/web/package.json", pkg("shop-web")),
        ("apps/shop/package.json", pkg("shop")),
        ("sites/blog/web/package.json", pkg("blog-web")),
    ]);
    assert_eq!(
        members(&ctx),
        [
            "blog-web -> sites/blog/web",
            "plugin-a -> packages/plugin-a",
            "shop-web -> apps/shop/web"
        ]
    );
}

#[test]
fn leaves_out_what_a_negated_glob_matches_wherever_it_is_listed() {
    let yaml = "packages:\n  - '!packages/legacy'\n  - packages/*\n  - \"apps/**\"\n  - \"!**/example\"\n  - '!examples/with-*'\n  - examples/*\n";
    let ctx = workspace(&[
        ("package.json", pkg("root")),
        ("pnpm-workspace.yaml", yaml.into()),
        ("packages/core/package.json", pkg("core")),
        ("packages/legacy/package.json", pkg("legacy")),
        ("apps/mobile/package.json", pkg("mobile")),
        (
            "apps/mobile/native/example/package.json",
            pkg("mobile-example"),
        ),
        ("examples/basic/package.json", pkg("example-basic")),
        ("examples/with-nx/package.json", pkg("example-nx")),
    ]);
    assert_eq!(
        members(&ctx),
        [
            "core -> packages/core",
            "example-basic -> examples/basic",
            "mobile -> apps/mobile"
        ]
    );
}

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
