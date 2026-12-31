// codechi:test rit
use super::detect_svelte::detect_svelte;
use ::resolve_base::context::MemoryContext;

// Fork src/resolution/frameworks/svelte.ts:53-70.
#[test]
fn dependencies_svelte_detects() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"svelte":"^5"}}"#);
    assert!(detect_svelte(&ctx));
}

// Fork src/resolution/frameworks/svelte.ts:53-70.
#[test]
fn dev_dependencies_sveltekit_detects() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"devDependencies":{"@sveltejs/kit":"^2"}}"#);
    assert!(detect_svelte(&ctx));
}

// Fork src/resolution/frameworks/svelte.ts:59-60: JavaScript truthiness.
#[test]
fn truthy_dependency_values_detect() {
    for value in [r#""yes""#, "true", "1", "{}", "[]"] {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", &format!(r#"{{"dependencies":{{"svelte":{value}}}}}"#));
        assert!(detect_svelte(&ctx), "value {value}");
    }
}

// Fork src/resolution/frameworks/svelte.ts:59-60.
#[test]
fn falsy_dependency_values_do_not_detect() {
    for value in [r#""""#, "false", "0", "null"] {
        let mut ctx = MemoryContext::default();
        ctx.add_disk_file("package.json", &format!(r#"{{"dependencies":{{"svelte":{value}}}}}"#));
        assert!(!detect_svelte(&ctx), "value {value}");
    }
}

// Fork src/resolution/frameworks/svelte.ts:59: devDependencies overwrite dependencies.
#[test]
fn dev_dependency_overrides_the_same_dependency() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"svelte":"5"},"devDependencies":{"svelte":false}}"#);
    assert!(!detect_svelte(&ctx));
}

// Fork src/resolution/frameworks/svelte.ts:63-70.
#[test]
fn invalid_json_falls_back_to_file_scan() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", "{ invalid");
    ctx.add_file("src/App.svelte", "");
    assert!(detect_svelte(&ctx));
}

// Fork src/resolution/frameworks/svelte.ts:68-70.
#[test]
fn svelte_file_without_package_json_detects() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.svelte", "");
    assert!(detect_svelte(&ctx));
}

// Fork src/resolution/frameworks/svelte.ts:53-70.
#[test]
fn react_and_typescript_project_does_not_detect() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("package.json", r#"{"dependencies":{"react":"19"}}"#);
    ctx.add_file("src/main.ts", "");
    assert!(!detect_svelte(&ctx));
}
