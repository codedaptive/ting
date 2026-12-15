use extract_preparse_csharp::CsharpExtractor;
use extract_base::tree_sitter::extract_tree_sitter_with;
use extract_base_context::ExtractCancel;
use ::shared_model::{ExtractionResult, NodeKind};

fn extract(source: &str) -> ExtractionResult {
    extract_tree_sitter_with("example.cs", source, &CsharpExtractor, &ExtractCancel::new(), 0, true, None).unwrap()
}

#[test]
fn zut_file_namespace_qualifies_class() {
    let result = extract("namespace A.B; class C {}\n");
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Class && n.qualified_name == "A.B::C"));
}

#[test]
fn zut_record_struct_is_a_struct() {
    let result = extract("record struct Point(int X);\n");
    assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Struct && n.name == "Point"));
}

#[test]
fn zut_imports_use_qualified_or_simple_child_and_statement_signature() {
    let result = extract("using System;\nusing System.Collections.Generic;\nusing static X.Y;\n");
    let imports: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import)
        .map(|n| (n.name.as_str(), n.signature.as_deref())).collect();
    assert_eq!(imports, [("System", Some("using System;")), ("System.Collections.Generic", Some("using System.Collections.Generic;")), ("X.Y", Some("using static X.Y;"))]);
}

#[test]
fn zut_constant_and_readonly_field_kinds() {
    let result = extract("class C { static readonly int A = 1; readonly int B = 2; }\n");
    assert!(result.nodes.iter().any(|n| n.name == "A" && n.kind == NodeKind::Constant));
    assert!(result.nodes.iter().any(|n| n.name == "B" && n.kind == NodeKind::Field));
}
