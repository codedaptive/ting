// codechi:test zit
//! Which specifiers are packages from outside the repository: manifests, built-ins, runtime prefixes, frameworks.

use serde_json::json;

use super::ProjectConfig;
use crate::test_support::disk_context;

fn pkg(path: &'static str, value: serde_json::Value) -> (&'static str, String) {
    (path, value.to_string())
}

#[test]
fn a_dependency_of_the_files_manifest_is_declared() {
    let ctx = disk_context(&[pkg(
        "package.json",
        json!({"name": "app", "dependencies": {"lodash": "^4", "@acme/ui": "^1"}}),
    )]);
    let cfg = ProjectConfig::default();
    assert!(cfg.is_declared_package(&ctx, "lodash", "src/a.ts"));
    assert!(cfg.is_declared_package(&ctx, "lodash/fp", "src/a.ts"));
    assert!(cfg.is_declared_package(&ctx, "@acme/ui/button", "src/a.ts"));
    assert!(!cfg.is_declared_package(&ctx, "express", "src/a.ts"));
}

#[test]
fn every_dependency_field_counts() {
    let ctx = disk_context(&[pkg(
        "package.json",
        json!({"devDependencies": {"a": "1"}, "peerDependencies": {"b": "1"}, "optionalDependencies": {"c": "1"}}),
    )]);
    let cfg = ProjectConfig::default();
    for name in ["a", "b", "c"] {
        assert!(cfg.is_declared_package(&ctx, name, "x.ts"), "{name}");
    }
}

#[test]
fn the_repositorys_own_packages_are_not_declared() {
    let ctx = disk_context(&[pkg(
        "package.json",
        json!({"name": "mine", "dependencies": {"sibling": "workspace:*", "shared": "file:../shared", "l": "link:../l"}}),
    )]);
    let cfg = ProjectConfig::default();
    for name in ["mine", "sibling", "shared", "l"] {
        assert!(!cfg.is_declared_package(&ctx, name, "src/a.ts"), "{name}");
    }
}

#[test]
fn an_enclosing_manifest_applies_to_a_nested_file() {
    let ctx = disk_context(&[
        pkg("package.json", json!({"dependencies": {"react": "18"}})),
        pkg(
            "apps/web/package.json",
            json!({"name": "web", "dependencies": {"vue": "3"}}),
        ),
    ]);
    let cfg = ProjectConfig::default();
    assert!(cfg.is_declared_package(&ctx, "vue", "apps/web/src/a.ts"));
    assert!(cfg.is_declared_package(&ctx, "react", "apps/web/src/a.ts"));
    assert!(!cfg.is_declared_package(&ctx, "vue", "apps/api/a.ts"));
}

#[test]
fn builtins_and_runtime_prefixes_are_declared_without_a_manifest() {
    let ctx = disk_context(&[]);
    let cfg = ProjectConfig::default();
    for source in [
        "fs",
        "node:fs",
        "path/posix",
        "bun:sqlite",
        "jsr:@std/path",
        "npm:chalk",
        "https://x.y/z.ts",
        "@std/assert",
    ] {
        assert!(cfg.is_declared_package(&ctx, source, "a.ts"), "{source}");
    }
    assert!(!cfg.is_declared_package(&ctx, "@/utils", "a.ts"));
}

#[test]
fn a_deno_import_map_entry_naming_a_registry_is_declared() {
    let ctx = disk_context(&[(
        "deno.jsonc",
        "{ // map\n \"imports\": {\"oak/\": \"jsr:@oak/oak/\", \"~/\": \"./src/\", \"chalk\": \"npm:chalk@5\"} }".to_string(),
    )]);
    let cfg = ProjectConfig::default();
    assert!(cfg.is_declared_package(&ctx, "oak", "a.ts"));
    assert!(cfg.is_declared_package(&ctx, "chalk", "a.ts"));
    assert!(!cfg.is_declared_package(&ctx, "~/x", "a.ts"));
}

#[test]
fn a_framework_virtual_module_is_declared_unless_the_repository_is_the_framework() {
    let ctx = disk_context(&[]);
    let cfg = ProjectConfig::default();
    assert!(cfg.is_declared_package(&ctx, "$app/stores", "src/a.ts"));
    assert!(cfg.is_declared_package(&ctx, "$env", "src/a.ts"));
    assert!(cfg.is_declared_package(&ctx, "astro:content", "src/a.ts"));
    assert!(!cfg.is_declared_package(&ctx, "$lib/x", "src/a.ts"));
    let own = disk_context(&[pkg("package.json", json!({"name": "@sveltejs/kit"}))]);
    assert!(!ProjectConfig::default().is_declared_package(&own, "$app/stores", "src/a.ts"));
}
