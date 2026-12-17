// codechi:test rit
use super::is_python_module_global;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:551-555: Python variables outside scopes are module globals, locals are not.
#[test]
fn zut_module_global_scope_and_language() {
    let mut ctx = MemoryContext::default();
    let mut f = node("f", NodeKind::Function, "f", "f", "a.py", Language::Python, 2);
    f.end_line = 4;
    ctx.add_node(f);
    assert!(is_python_module_global(&node("global", NodeKind::Variable, "x", "x", "a.py", Language::Python, 1), &ctx));
    assert!(!is_python_module_global(&node("local", NodeKind::Variable, "x", "x", "a.py", Language::Python, 3), &ctx));
    assert!(!is_python_module_global(&node("js", NodeKind::Variable, "x", "x", "a.py", Language::Javascript, 1), &ctx));
}
