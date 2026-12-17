use resolve_base_python::python_imports_in_scope;
use resolve_context_memory::MemoryContext;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_base_model::types::ImportMapping;
use ::shared_model::{EdgeKind, Language, NodeKind};

fn mapping(local: &str, source: &str, exported: &str, namespace: bool) -> ImportMapping {
    ImportMapping {
        local_name: local.into(), exported_name: exported.into(), source: source.into(),
        is_default: false, is_namespace: namespace, resolved_path: None,
    }
}

fn scope(content: &str, imports: &[ImportMapping]) -> Vec<ImportMapping> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.py", content);
    let mut f = node("run", NodeKind::Function, "run", "run", "main.py", Language::Python, 1);
    f.end_line = content.lines().count() as u32;
    ctx.add_node(f);
    let r = uref("run", "ledger.append", EdgeKind::Calls.into(), "main.py", Language::Python, content.lines().count() as u32);
    python_imports_in_scope(&r, imports, &ctx)
}

// Fork import-resolver.ts:3659-3669: a local from-import in another function is not the module binding.
#[test]
fn zut_stage3_module_scope_filters_disagreeing_mappings() {
    let imports = vec![mapping("other", "pkg", "other", false), mapping("other", "pkg.other", "*", true), mapping("unrelated", "pkg", "unrelated", false)];
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.py", "import pkg.other as other\ndef unrelated_fn():\n    from pkg import other\ndef run():\n    other.update()\n");
    let mut unrelated = node("unrelated_fn", NodeKind::Function, "unrelated_fn", "unrelated_fn", "main.py", Language::Python, 2);
    unrelated.end_line = 3;
    ctx.add_node(unrelated);
    let mut function = node("run", NodeKind::Function, "run", "run", "main.py", Language::Python, 4);
    function.end_line = 5;
    ctx.add_node(function);
    let r = uref("run", "other.update", EdgeKind::Calls.into(), "main.py", Language::Python, 5);
    assert_eq!(python_imports_in_scope(&r, &imports, &ctx), vec![imports[1].clone(), imports[2].clone()]);
}

#[test]
fn zut_gap3_local_parameter_removes_only_receiver_mappings() {
    let imports = vec![mapping("ledger", "pkg", "ledger", false), mapping("other", "pkg", "other", false)];
    assert_eq!(scope("def run(ledger):\n    ledger.append(1)\n", &imports), vec![imports[1].clone()]);
}

#[test]
fn zut_gap3_shadowed_dotted_namespace_head_loses_mapping() {
    let imports = vec![mapping("sub", "pkg.sub", "*", true)];
    let mut ctx = MemoryContext::default();
    ctx.add_file("main.py", "def run(pkg):\n    pkg.append(1)\n");
    let mut f = node("run", NodeKind::Function, "run", "run", "main.py", Language::Python, 1);
    f.end_line = 2;
    ctx.add_node(f);
    let r = uref("run", "pkg.append", EdgeKind::Calls.into(), "main.py", Language::Python, 2);
    assert!(python_imports_in_scope(&r, &imports, &ctx).is_empty());
}

#[test]
fn zut_gap3_global_preserves_module_mapping() {
    let imports = vec![mapping("ledger", "pkg", "ledger", false)];
    assert_eq!(scope("def run():\n    global ledger\n    ledger.append(1)\n", &imports), imports);
}

#[test]
fn zut_gap3_function_import_keeps_only_matching_binding() {
    let imports = vec![mapping("ledger", "pkg", "ledger", false), mapping("ledger", "other", "ledger", false)];
    assert_eq!(scope("def run():\n    from other import ledger\n    ledger.append(1)\n", &imports), vec![imports[1].clone()]);
}
