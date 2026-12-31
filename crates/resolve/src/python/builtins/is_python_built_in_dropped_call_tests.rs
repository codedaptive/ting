// codechi:test rit
use super::is_python_built_in_dropped_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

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
fn zut_gap3_imported_project_module_call_is_kept() {
    let ctx = gap3_context("from pkg import ledger\n\ndef run():\n    ledger.append(1)\n", "run", 3, 4);
    let r = uref("run", "ledger.append", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 4);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn zut_gap3_parameter_shadows_import_and_call_is_dropped() {
    let ctx = gap3_context("from pkg import ledger\n\ndef shadow(ledger):\n    ledger.append(2)\n", "shadow", 3, 4);
    let r = uref("shadow", "ledger.append", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 4);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn zut_gap3_stdlib_import_call_is_dropped() {
    let ctx = gap3_context("import re\n\ndef run():\n    re.split('x', text)\n", "run", 3, 4);
    let r = uref("run", "re.split", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 4);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn zut_gap3_unimported_receiver_call_is_dropped() {
    let ctx = gap3_context("def run():\n    items.append(1)\n", "run", 1, 2);
    let r = uref("run", "items.append", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 2);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn zut_gap3_function_local_alias_without_file_mapping_is_dropped() {
    let ctx = gap3_context("def run():\n    import pkg.ledger as lg\n    lg.append(1)\n", "run", 1, 3);
    let r = uref("run", "lg.append", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 3);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn zut_gap3_function_local_project_alias_with_file_mapping_is_kept() {
    let ctx = gap3_context("from pkg import ledger as lg\n\ndef run():\n    import pkg.ledger as lg\n    lg.append(1)\n", "run", 3, 5);
    let r = uref("run", "lg.append", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 5);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}

#[test]
fn zut_gap3_unresolved_function_local_alias_overrides_project_file_mapping() {
    let ctx = gap3_context("from pkg import ledger as lg\n\ndef run():\n    import pkg.missing as lg\n    lg.append(1)\n", "run", 3, 5);
    let r = uref("run", "lg.append", EdgeKind::Calls.into(), "pkg/main.py", Language::Python, 5);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3780-3787: calls on a built-in type receiver are dropped.
#[test]
fn zut_builtin_call_type_receiver_is_dropped() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "str.join", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3785-3787: a built-in type receiver is dropped whatever the method, even one no built-in has.
#[test]
fn zut_builtin_call_type_receiver_with_other_method_is_dropped() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "dict.fromkeys", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3796-3806: a same-file module collection beats a coincidentally named class.
#[test]
fn zut_builtin_call_collection_beats_capitalized_class() {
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

// Fork index.ts:3796,3808-3816: a built-in method with no capitalized class is dropped.
#[test]
fn zut_builtin_call_method_without_capitalized_class_is_dropped() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "backend.write", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3808-3816: a capitalized project class keeps the call.
#[test]
fn zut_builtin_call_capitalized_project_class_is_kept() {
    let mut ctx = MemoryContext::default();
    let mut class = node("Backend", NodeKind::Class, "Backend", "Backend", "b.py", Language::Python, 1);
    class.end_line = 1;
    ctx.add_node(class);
    let r = uref("caller", "backend.write", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3796-3817: a non-built-in method keeps the call.
#[test]
fn zut_builtin_call_non_builtin_method_is_kept() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "backend.complete", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3772-3780: the Python dotted-call gate does not apply to another language.
#[test]
fn zut_builtin_call_non_python_is_kept() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "backend.write", EdgeKind::Calls.into(), "a.js", Language::Javascript, 1);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:1774-1777: only call references take this receiver-call gate.
#[test]
fn zut_builtin_call_non_call_is_kept() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "backend.write", EdgeKind::References.into(), "a.py", Language::Python, 1);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}
