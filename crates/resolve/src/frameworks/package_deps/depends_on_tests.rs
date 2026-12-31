// codechi:test rit
use super::depends_on;
use ::resolve_base::context::MemoryContext;

// Fork frameworks/package-deps.ts:77-84,122-125.
#[test]
fn zut_detects_root_dev_dependency() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"devDependencies":{"@sveltejs/kit":"1"}}"#);
    assert!(depends_on(&ctx, &["@sveltejs/kit"]));
}

// Fork frameworks/package-deps.ts:77-84,122-125.
#[test]
fn zut_detects_peer_dependency() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"peerDependencies":{"@sveltejs/kit":"1"}}"#);
    assert!(depends_on(&ctx, &["@sveltejs/kit"]));
}

// Fork frameworks/package-deps.ts:53-66,77-84,122-125.
#[test]
fn zut_probes_second_level_manifest_from_indexed_file() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("apps/web/src/main.js", "");
    ctx.add_disk_file("apps/web/package.json", r#"{"dependencies":{"@sveltejs/kit":"1"}}"#);
    assert!(depends_on(&ctx, &["@sveltejs/kit"]));
}

// Fork frameworks/package-deps.ts:122-125.
#[test]
fn zut_absent_dependency_does_not_detect() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"other":"1"}}"#);
    assert!(!depends_on(&ctx, &["@sveltejs/kit"]));
}
