use resolve_base_python::python_function_module_alias;
use resolve_context_memory::MemoryContext;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, NodeKind};

fn alias(content: &str) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.py", content);
    let mut f = node("run", NodeKind::Function, "run", "run", "main.py", Language::Python, 1);
    f.end_line = content.lines().count() as u32;
    ctx.add_node(f);
    let r = uref("run", "lg.append", EdgeKind::Calls.into(), "main.py", Language::Python, content.lines().count() as u32);
    python_function_module_alias("lg", &r, &ctx)
}

// Fork name-matcher.ts:695-710, 723-735: the local veto checks every enclosing function.
#[test]
fn zut_stage3_enclosing_parameter_vetoes_inner_module_alias() {
    for (header, expected) in [("def outer(lg):", None), ("def outer():", Some("pkg.ledger".to_string()))] {
        let content = format!("{header}\n    def inner():\n        import pkg.ledger as lg\n        lg.append(1)\n");
        let mut ctx = MemoryContext::default();
        ctx.add_file("main.py", &content);
        let mut outer = node("outer", NodeKind::Function, "outer", "outer", "main.py", Language::Python, 1);
        outer.end_line = 4;
        ctx.add_node(outer);
        let mut inner = node("inner", NodeKind::Function, "inner", "inner", "main.py", Language::Python, 2);
        inner.end_line = 4;
        ctx.add_node(inner);
        let r = uref("inner", "lg.append", EdgeKind::Calls.into(), "main.py", Language::Python, 4);
        assert_eq!(python_function_module_alias("lg", &r, &ctx), expected, "{header}");
    }
}

#[test]
fn zut_gap3_dotted_function_import_alias_returns_module() {
    assert_eq!(alias("def run():\n    import pkg.ledger as lg\n    lg.append(1)\n"), Some("pkg.ledger".into()));
}

#[test]
fn zut_gap3_undotted_function_import_is_not_alias() {
    assert_eq!(alias("def run():\n    import ledger as lg\n    lg.append(1)\n"), None);
}

#[test]
fn zut_gap3_assignment_in_same_function_disqualifies_alias() {
    assert_eq!(alias("def run():\n    import pkg.ledger as lg\n    lg = other\n    lg.append(1)\n"), None);
}

#[test]
fn zut_gap3_multiple_imported_modules_disqualify_alias() {
    assert_eq!(alias("def run():\n    import pkg.ledger as lg\n    import other.ledger as lg\n    lg.append(1)\n"), None);
}
