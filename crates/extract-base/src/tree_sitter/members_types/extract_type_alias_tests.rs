// codechi:test rit
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_type_alias() {
    let result = run("typescript", Language::Typescript, "type Alias = Custom;");
    let node = result.nodes.iter().find(|n| n.name == "Alias").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "Custom"));
}

#[test]
fn u3_ccpp_alias_typedef_references_tag_but_not_its_own_name() {
    use super::native_fixture::Native;
    use crate::tree_sitter::extract_tree_sitter;
    use ::shared::{EdgeKind, ReferenceKind};
    let native = Native { aliases: &["type_definition"], name: "declarator", ..Native::new("c", Language::C) };
    let result = extract_tree_sitter("aliases.c", "typedef struct redisObject robj;\ntypedef struct dict dict;\n", &native);
    let robj = result.nodes.iter().find(|n| n.name == "robj").expect("robj alias");
    let refs: Vec<_> = result.unresolved_references.iter()
        .filter(|r| r.from_node_id == robj.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.reference_name.as_str(), r.line, r.column)).collect();
    assert_eq!(refs, [("redisObject", 1, 15)]);
    let dict = result.nodes.iter().find(|n| n.name == "dict").expect("dict alias");
    assert!(!result.unresolved_references.iter().any(|r| r.from_node_id == dict.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)));
}

#[test]
fn u3_ccpp_alias_using_reads_standard_template_arguments() {
    use super::native_fixture::Native;
    use crate::tree_sitter::extract_tree_sitter;
    use ::shared::{EdgeKind, ReferenceKind};
    let native = Native { aliases: &["alias_declaration"], name: "declarator", ..Native::new("cpp", Language::Cpp) };
    let result = extract_tree_sitter("aliases.cpp", "using Foos = std::vector<Foo>;\n", &native);
    let alias = result.nodes.iter().find(|n| n.name == "Foos").expect("Foos alias");
    let refs: Vec<_> = result.unresolved_references.iter()
        .filter(|r| r.from_node_id == alias.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.reference_name.as_str(), r.line, r.column)).collect();
    assert_eq!(refs, [("Foo", 1, 25)]);
}
