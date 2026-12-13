//! Port of tsconfig-extends-aliases.test.ts: `paths` and `baseUrl` through `extends` chains, and a baseUrl alone.

use serde_json::json;

use resolve_base_aliases::{alias_and_base_url_candidates, apply_aliases, load_project_aliases};
use resolve_base_model::test_support::disk_context;

fn file(path: &'static str, content: serde_json::Value) -> (&'static str, String) {
    (path, content.to_string())
}

#[test]
fn zut_follows_a_multi_hop_chain_and_accepts_an_extensionless_relative_target() {
    let ctx = disk_context(&[
        file(
            "tsconfig.root.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"@app/*": ["packages/*/src"]}}}),
        ),
        file("tsconfig.mid.json", json!({"extends": "./tsconfig.root"})),
        file("tsconfig.json", json!({"extends": "./tsconfig.mid.json"})),
    ]);
    assert_eq!(
        apply_aliases("@app/ui", &load_project_aliases(&ctx, "").unwrap()),
        ["packages/ui/src"]
    );
}

#[test]
fn zut_resolves_an_extends_package_specifier_through_node_modules() {
    let ctx = disk_context(&[
        file(
            "node_modules/@acme/tsconfig/tsconfig.json",
            json!({"compilerOptions": {"paths": {"@acme/*": ["../../../src/*"]}}}),
        ),
        file("tsconfig.json", json!({"extends": "@acme/tsconfig"})),
    ]);
    assert_eq!(
        apply_aliases("@acme/thing", &load_project_aliases(&ctx, "").unwrap()),
        ["src/thing"]
    );
}

#[test]
fn zut_resolves_inherited_paths_against_the_config_that_declared_them_not_the_root() {
    let ctx = disk_context(&[
        file(
            "config/tsconfig.base.json",
            json!({"compilerOptions": {"paths": {"~/*": ["src/*"]}}}),
        ),
        file(
            "tsconfig.json",
            json!({"extends": "./config/tsconfig.base.json"}),
        ),
    ]);
    assert_eq!(
        apply_aliases("~/foo", &load_project_aliases(&ctx, "").unwrap()),
        ["config/src/foo"]
    );
}

#[test]
fn zut_honours_an_inherited_base_url_relative_to_the_file_that_declared_it() {
    let ctx = disk_context(&[
        file(
            "config/tsconfig.base.json",
            json!({"compilerOptions": {"baseUrl": "..", "paths": {"~/*": ["src/*"]}}}),
        ),
        file(
            "tsconfig.json",
            json!({"extends": "./config/tsconfig.base.json"}),
        ),
    ]);
    assert_eq!(
        apply_aliases("~/foo", &load_project_aliases(&ctx, "").unwrap()),
        ["src/foo"]
    );
}

#[test]
fn zut_lets_the_nearest_config_override_inherited_paths_and_base_url() {
    let ctx = disk_context(&[
        file(
            "tsconfig.base.json",
            json!({"compilerOptions": {"baseUrl": "base-dir", "paths": {"@x/*": ["from-base/*"]}}}),
        ),
        file(
            "tsconfig.json",
            json!({"extends": "./tsconfig.base.json",
            "compilerOptions": {"baseUrl": "own-dir", "paths": {"@x/*": ["from-child/*"]}}}),
        ),
    ]);
    assert_eq!(
        apply_aliases("@x/y", &load_project_aliases(&ctx, "").unwrap()),
        ["own-dir/from-child/y"]
    );
}

#[test]
fn zut_terminates_on_a_cyclic_extends_chain_and_still_uses_what_it_reached() {
    let ctx = disk_context(&[
        file("tsconfig.json", json!({"extends": "./a.json"})),
        file(
            "a.json",
            json!({"extends": "./b.json", "compilerOptions": {"paths": {"@cycle/*": ["from-a/*"]}}}),
        ),
        file("b.json", json!({"extends": "./a.json"})),
    ]);
    assert_eq!(
        apply_aliases("@cycle/x", &load_project_aliases(&ctx, "").unwrap()),
        ["from-a/x"]
    );
}

#[test]
fn zut_falls_back_to_tsconfig_base_json_behind_a_solution_style_root_config() {
    let ctx = disk_context(&[
        file(
            "tsconfig.base.json",
            json!({"compilerOptions": {"baseUrl": ".", "paths": {"@scope/*": ["libs/*/src/index.ts"]}}}),
        ),
        file(
            "tsconfig.json",
            json!({"compileOnSave": false, "files": [], "include": [], "references": [{"path": "./libs/lib-name"}]}),
        ),
    ]);
    let aliases = load_project_aliases(&ctx, "").unwrap();
    assert_eq!(
        apply_aliases("@scope/lib-name", &aliases),
        ["libs/lib-name/src/index.ts"]
    );
}

mod precedence;
