use super::{extract_tree_sitter, DartExtractor};
use shared_model::{EdgeKind, ReferenceKind};

/// Read references from the function body, including the type argument of a generic call.
fn references(source: &str) -> Vec<(String, u32)> {
    let result = extract_tree_sitter("lib/reads.dart", source, &DartExtractor);
    let owner = super::node(&result, "f");
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| {
            assert_eq!(r.from_node_id, owner.id);
            (r.reference_name.clone(), r.column)
        })
        .collect()
}

#[test]
fn zut_plain_and_conditional_reads_are_placed_on_the_member() {
    assert_eq!(
        references("void f(s, t) {\n  var a = s.area;\n  var b = t?.label;\n}\n"),
        [("s.area".to_string(), 12), ("t.label".to_string(), 13)]
    );
}

#[test]
fn zut_a_called_member_is_no_read() {
    assert_eq!(references("void f(x) {\n  x.grow();\n}\n"), []);
}

#[test]
fn zut_a_misparsed_generic_call_is_no_read() {
    assert_eq!(
        references("void f(ref) {\n  ref.read<Repo>(repoProvider);\n}\n"),
        [("Repo".to_string(), 11)]
    );
}

#[test]
fn zut_a_read_off_a_call_has_no_plain_receiver() {
    assert_eq!(references("void f(x) {\n  var a = x.make().size;\n}\n"), []);
}
