// codechi:test rit
use super::is_python_project_module;
use ::resolve_base::context::MemoryContext;

// Fork name-matcher.ts:4933-4937: file and package suffixes count as project modules.
#[test]
fn zut_project_module_suffix_and_missing() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/pkg/mod.py", "");
    ctx.add_file("vendor/requests/__init__.py", "");
    assert!(is_python_project_module("pkg.mod", "use.py", &ctx));
    assert!(is_python_project_module("requests", "use.py", &ctx));
    assert!(!is_python_project_module("missing", "use.py", &ctx));
}
