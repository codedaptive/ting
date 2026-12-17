// codechi:test rit
// Fork 4fdda779 languages/dart.ts:558-579: a static final / const is a constant that owns its initializer. These run
// the whole walker, so they are integration tests.

mod integration {
    use super::super::DartExtractor;
    use crate::tree_sitter::extract_tree_sitter;

    #[test]
    fn zit_a_top_level_const_is_a_constant_with_its_initializer_as_signature() {
        let result = extract_tree_sitter("a.dart", "const limit = Limit(3);\n", &DartExtractor);
        let constant = result.nodes.iter().find(|n| n.name == "limit").unwrap();
        assert_eq!(constant.kind.as_str(), "constant");
        // The grammar puts a call's arguments in a sibling `selector`, so the initializer node is the callee alone:
        // the fork's dart-lang/path DB has `posix` as `= Context` for `Context(style: Style.posix)`.
        assert_eq!(constant.signature.as_deref(), Some("= Limit"));
    }

    #[test]
    fn zit_the_initializer_calls_and_types_belong_to_the_constant() {
        let result = extract_tree_sitter("a.dart", "final repo = Family<Report>(build(1));\n", &DartExtractor);
        let id = &result.nodes.iter().find(|n| n.name == "repo").unwrap().id;
        let mut refs: Vec<_> = result
            .unresolved_references
            .iter()
            .filter(|r| &r.from_node_id == id)
            .map(|r| (r.reference_kind.as_str(), r.reference_name.as_str()))
            .collect();
        refs.sort();
        assert!(refs.contains(&("calls", "build")), "{refs:?}");
        assert!(refs.contains(&("references", "Report")), "{refs:?}");
    }
}
