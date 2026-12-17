use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_python_builtins::is_python_built_in_dropped_call;

fn gap3_context(content: &str, function: &str, start: u32, end: u32) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file("pkg/main.py", content);
    ctx.add_file("pkg/__init__.py", "");
    ctx.add_file("pkg/ledger.py", "def append(x):\n    return x\n");
    let mut scope = node(function, NodeKind::Function, function, function, "pkg/main.py", Language::Python, start);
    scope.end_line = end;
    ctx.add_node(scope);
    ctx
}

#[test]
fn gap3_imported_project_module_call_is_kept() {
    let ctx = gap3_context("from pkg import ledger\n\ndef run():\n    ledger.append(1)\n", "run", 3, 4);
    let r = uref("run", "ledger.append", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 4);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn gap3_parameter_shadows_import_and_call_is_dropped() {
    let ctx = gap3_context("from pkg import ledger\n\ndef shadow(ledger):\n    ledger.append(2)\n", "shadow", 3, 4);
    let r = uref("shadow", "ledger.append", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 4);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn gap3_stdlib_import_call_is_dropped() {
    let ctx = gap3_context("import re\n\ndef run():\n    re.split('x', text)\n", "run", 3, 4);
    let r = uref("run", "re.split", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 4);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn gap3_unresolved_function_local_alias_overrides_project_file_mapping() {
    let ctx = gap3_context("from pkg import ledger as lg\n\ndef run():\n    import pkg.missing as lg\n    lg.append(1)\n", "run", 3, 5);
    let r = uref("run", "lg.append", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 5);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn builtin_call_collection_beats_capitalized_class() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "items = []\ndef run():\n    items.append(x)\n");
    let mut items = node("items", NodeKind::Variable, "items", "items", "a.py", Language::Python, 1);
    items.signature = Some("= []".into());
    items.end_line = 1;
    ctx.add_node(items);
    let mut class = node("Items", NodeKind::Class, "Items", "Items", "types.py", Language::Python, 1);
    class.end_line = 1;
    ctx.add_node(class);
    let r = uref("caller", "items.append", EdgeKind::Calls.into(), "a.py", Language::Python, 3);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn builtin_call_capitalized_project_class_is_kept() {
    let mut ctx = MemoryContext::default();
    let mut class = node("Backend", NodeKind::Class, "Backend", "Backend", "b.py", Language::Python, 1);
    class.end_line = 1;
    ctx.add_node(class);
    let r = uref("caller", "backend.write", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}
