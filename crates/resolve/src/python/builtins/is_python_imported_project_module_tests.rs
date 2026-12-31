// codechi:test rit
use super::is_python_imported_project_module;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn imported(content: &str, receiver: &str, project_file: Option<&str>) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("pkg/main.py", content);
    ctx.add_file("pkg/__init__.py", "");
    if let Some(file) = project_file { ctx.add_file(file, ""); }
    let start = content.lines().position(|line| line.starts_with("def run")).unwrap() as u32 + 1;
    let end = content.lines().count() as u32;
    let mut f = node("run", NodeKind::Function, "run", "run", "pkg/main.py", Language::Python, start);
    f.end_line = end;
    ctx.add_node(f);
    let r = uref("run", &format!("{receiver}.append"), EdgeKind::Calls.into(), "pkg/main.py", Language::Python, end);
    is_python_imported_project_module(&r, receiver, &ctx)
}

#[test]
fn zut_gap3_from_import_resolves_project_submodule() {
    assert!(imported("from pkg import ledger\ndef run():\n    ledger.append(1)\n", "ledger", Some("pkg/ledger.py")));
}

#[test]
fn zut_gap3_dotted_namespace_resolves_project_submodule() {
    assert!(imported("import pkg.ledger\ndef run():\n    ledger.append(1)\n", "ledger", Some("pkg/ledger.py")));
}

#[test]
fn zut_gap3_missing_submodule_does_not_resolve() {
    assert!(!imported("from pkg import ledger\ndef run():\n    ledger.append(1)\n", "ledger", None));
}

#[test]
fn zut_gap3_stdlib_is_external_even_with_project_namesake() {
    assert!(!imported("import re\ndef run():\n    re.append(1)\n", "re", Some("re.py")));
}

#[test]
fn zut_gap3_parameter_hides_project_import() {
    assert!(!imported("from pkg import ledger\ndef run(ledger):\n    ledger.append(1)\n", "ledger", Some("pkg/ledger.py")));
}

#[test]
fn zut_gap3_local_alias_without_file_mapping_is_not_project_module() {
    let content = "def run():\n    import pkg.ledger as lg\n    lg.append(1)\n";
    assert!(!imported(content, "lg", Some("pkg/ledger.py")));
}

#[test]
fn zut_gap3_local_alias_with_file_mapping_resolves_project_module() {
    let content = "from pkg import ledger as lg\ndef run():\n    import pkg.ledger as lg\n    lg.append(1)\n";
    assert!(imported(content, "lg", Some("pkg/ledger.py")));
}

#[test]
fn zut_gap3_unresolved_local_alias_overrides_project_file_mapping() {
    let content = "from pkg import ledger as lg\ndef run():\n    import pkg.missing as lg\n    lg.append(1)\n";
    assert!(!imported(content, "lg", Some("pkg/ledger.py")));
}
