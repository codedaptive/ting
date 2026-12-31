// codechi:test rit
use super::detect_astro::detect_astro;
use ::resolve_base::context::MemoryContext;

// Fork astro.ts:31-44.
#[test]
fn zut_detects_truthy_astro_dependency_with_dev_override() {
    for (json, expected) in [
        (r#"{"dependencies":{"astro":"^5"}}"#, true),
        (r#"{"devDependencies":{"astro":{}}}"#, true),
        (r#"{"dependencies":{"astro":"^5"},"devDependencies":{"astro":false}}"#, false),
        (r#"{"dependencies":{"astro":0}}"#, false),
        (r#"{"dependencies":{"astro":""}}"#, false),
        ("not json", false),
        ("null", false),
        ("[]", false),
    ] {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", json);
        assert_eq!(detect_astro(&ctx), expected, "{json}");
    }
}

// Fork astro.ts:31-49.
#[test]
fn zut_invalid_package_falls_back_to_indexed_astro_files() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", "{");
    ctx.add_file("src/Card.astro", "");
    assert!(detect_astro(&ctx));
}

// Fork astro.ts:31-49.
#[test]
fn zut_nested_package_and_similar_extensions_do_not_detect() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("nested/package.json", r#"{"dependencies":{"astro":"1"}}"#);
    ctx.add_file("src/Card.astro.txt", "");
    assert!(!detect_astro(&ctx));
}
