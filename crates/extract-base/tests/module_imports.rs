#[path = "support/checked.rs"]
mod checked;
use checked::extract;
use shared_model::{EdgeKind, ExtractionResult, Language, NodeKind, ReferenceKind};
use extract_probes::Imports;

fn import_refs(result: &ExtractionResult) -> Vec<(&str, &str)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str()))
        .collect()
}

#[test]
fn recovery_u3_python_wildcard_from_import_links_no_name() {
    let result = extract("src/test.py", "from pkg import *\n", Imports(Language::Python));
    assert_eq!(result.nodes.len(), 2);
    assert_eq!(result.nodes[1].kind, NodeKind::Import);
    assert!(import_refs(&result).is_empty());
}

#[test]
fn recovery_u3_python_import_statement_links_each_dotted_module_in_order() {
    let result = extract("src/test.py", "import os.path, sys as s\n", Imports(Language::Python));
    assert_eq!(
        import_refs(&result),
        [("file:src/test.py", "os.path"), ("file:src/test.py", "sys")]
    );
}

#[test]
fn recovery_u3_declined_import_hook_creates_no_import_node() {
    let result = extract("src/test.rs", "use module::Item;", Imports(Language::Rust));
    assert_eq!(result.nodes.len(), 1);
    assert_eq!(result.nodes[0].kind, NodeKind::File);
}

#[test]
fn a_side_effect_import_keeps_only_its_module_reference() {
    let result = extract("src/test.ts", "import './x';", Imports(Language::Typescript));
    assert_eq!(import_refs(&result), [("file:src/test.ts", "./x")]);
}

#[test]
fn recovery_u3_ts_reexport_links_each_named_export_by_its_source_name() {
    let result = extract(
        "src/test.ts",
        "export { A, B as C, default } from './x';\nexport * from './y';\n",
        Imports(Language::Typescript),
    );
    let references: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(references, [("./x", 1, 0), ("A", 1, 9), ("B", 1, 12), ("./y", 2, 0)]);
}
