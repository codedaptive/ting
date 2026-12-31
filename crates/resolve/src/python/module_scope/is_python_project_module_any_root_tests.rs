// codechi:test rit
use super::is_python_project_module_any_root;
use ::resolve_base::context::MemoryContext;

// Fork name-matcher.ts:4982-4985: each suffix is tried as an import root.
#[test]
fn zut_project_module_any_root_checks_suffixes() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("pkg/leaf.py", "");
    assert!(is_python_project_module_any_root("service.pkg.leaf", "use.py", &ctx));
    assert!(!is_python_project_module_any_root("service.pkg.absent", "use.py", &ctx));
}
