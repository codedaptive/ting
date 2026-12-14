#[path = "support/checked.rs"]
mod checked;
use checked::extract;
use shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};
use extract_probes::Classes;

/// Check the links on the extracted class, including their owner and source order.
fn bases(path: &str, source: &str, language: Language, owner: &str) -> Vec<String> {
    let result = extract(path, source, Classes(language));
    let mut matches = result.nodes.iter().filter(|n| n.name == owner);
    let class = matches.next().expect("missing class");
    assert_eq!(class.kind, NodeKind::Class);
    assert!(matches.next().is_none(), "duplicate class {owner}");
    result
        .unresolved_references
        .into_iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Extends))
        .map(|r| {
            assert_eq!(r.from_node_id, class.id);
            r.reference_name
        })
        .collect()
}

#[test]
fn recovery_u3_csharp_base_list_links_each_base() {
    let source = "class Movie : BaseItem, IPlugin {}\n";
    assert_eq!(
        bases("src/test.cs", source, Language::Csharp, "Movie"),
        ["BaseItem", "IPlugin"]
    );
}

#[test]
fn recovery_u3_python_bases_link_names_and_attributes_but_not_keywords() {
    let source = "class A(B, m.C, metaclass=M):\n    pass\n";
    assert_eq!(bases("src/test.py", source, Language::Python, "A"), ["B", "m.C"]);
}
