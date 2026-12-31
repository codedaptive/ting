// codechi:test rit
use super::declared_dependencies::declared_dependencies;
use ::resolve_base::context::MemoryContext;
use std::collections::BTreeSet;

// Fork frameworks/package-deps.ts:77-87.
#[test]
fn zut_broken_manifest_contributes_no_names() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"@sveltejs/kit":"1"}"#);
    assert_eq!(declared_dependencies(&ctx), BTreeSet::new());
}

// Fork frameworks/package-deps.ts:56-66,82-83: every group of the root and nested manifests, never node_modules'.
#[test]
fn zut_collects_all_groups_from_root_and_nested_manifests() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"a":"1"},"peerDependencies":{"b":"1"}}"#);
    ctx.add_file("web/src/main.ts", "");
    ctx.add_disk_file("web/package.json", r#"{"devDependencies":{"c":"1"}}"#);
    ctx.add_file("node_modules/x/index.js", "");
    ctx.add_disk_file("node_modules/package.json", r#"{"dependencies":{"hidden":"1"}}"#);
    let expected: BTreeSet<String> = ["a", "b", "c"].map(String::from).into();
    assert_eq!(declared_dependencies(&ctx), expected);
}

// Fork frameworks/package-deps.ts:67-76: a manifest three levels down, above script code.
#[test]
fn zut_reads_deep_manifest_above_script_code() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/Web/ClientApp/src/main.ts", "");
    ctx.add_disk_file("src/Web/ClientApp/package.json", r#"{"dependencies":{"@angular/core":"1"}}"#);
    let expected: BTreeSet<String> = ["@angular/core".to_string()].into();
    assert_eq!(declared_dependencies(&ctx), expected);
}
