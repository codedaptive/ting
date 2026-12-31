// codechi:test zit
//! Interface classification, the import hook's outcomes, and component supertypes read by the walker.

use super::test_support::with_first;
use super::CfscriptExtractor;
use ::extract_base::tree_sitter::LanguageHooks;
use ::shared::NodeKind;

#[test]
fn zut_classify_class_reads_the_first_token() {
    let hooks = CfscriptExtractor;
    assert_eq!(with_first("interface { }", "component", |n, _| hooks.classify_class(n)), NodeKind::Interface);
    assert_eq!(with_first("component { }", "component", |n, _| hooks.classify_class(n)), NodeKind::Class);
}

mod integration {
    use super::super::test_support::{refs, run};
    use ::shared::{EdgeKind, NodeKind};

    #[test]
    fn zit_component_scope_includes_and_imports_are_import_nodes_with_references() {
        let source = "import com.foo.Bar;\ncomponent {\n include \"formlistshared.cfm\";\n include \"#v#\";\n}\n";
        let result = run("f.cfc", source);
        assert_eq!(refs(&result, EdgeKind::Imports), vec![("com.foo.Bar", 1), ("formlistshared.cfm", 3)]);
        let imports: Vec<&str> =
            result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
        assert_eq!(imports, vec!["com.foo.Bar", "formlistshared.cfm"]);
    }

    // tree-sitter.ts:8354-8380: labels in any case, quotes stripped, implements comma-split with empties dropped,
    // each reference from the component at the value's line.
    #[test]
    fn zit_extends_and_implements_attributes_are_references_from_the_component() {
        let result =
            run("H.cfc", "component output=false EXTENDS=\"app.Base\"\n implements=\" IFoo , ,IBar\" {\n function run() {}\n}\n");
        assert_eq!(refs(&result, EdgeKind::Extends), vec![("app.Base", 1)]);
        assert_eq!(refs(&result, EdgeKind::Implements), vec![("IFoo", 2), ("IBar", 2)]);
        let class = result.nodes.iter().find(|n| n.kind == NodeKind::Class).unwrap();
        let from_class = result.unresolved_references.iter().filter(|r| r.from_node_id == class.id).count();
        assert_eq!(from_class, 3);
    }

    #[test]
    fn zit_a_component_without_supertype_attributes_has_none() {
        let result = run("H.cfc", "component accessors=\"true\" {\n}\n");
        assert!(refs(&result, EdgeKind::Extends).is_empty() && refs(&result, EdgeKind::Implements).is_empty());
    }

    // tree-sitter.ts:8354-8357: `interface extends="IBase" { }` is a `component` too, so the interface extends
    // `IBase`; `extends` is never split, so a comma stays in the one name.
    #[test]
    fn zit_an_interface_extends_its_base() {
        let result = run("I.cfc", "interface extends=\"IBase\" {\n}\n");
        let interface = result.nodes.iter().find(|n| n.kind == NodeKind::Interface).unwrap();
        let extends: Vec<_> = result
            .unresolved_references
            .iter()
            .filter(|r| r.reference_kind == ::shared::ReferenceKind::Edge(EdgeKind::Extends))
            .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str(), r.line, r.column))
            .collect();
        assert_eq!(extends, vec![(interface.id.as_str(), "IBase", 1, 18)]);
        let listed = run("I.cfc", "interface extends='IBase, IOther' {\n}\n");
        assert_eq!(refs(&listed, EdgeKind::Extends), vec![("IBase, IOther", 1)]);
    }
}
