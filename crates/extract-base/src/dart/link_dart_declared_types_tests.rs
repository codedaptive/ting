// codechi:test rit
// Fork 4fdda779 languages/dart.ts:580-597, 605-610: a field's declared type is its class's, a top-level
// variable's the file's. These run the whole walker, so they are integration tests.

mod integration {
    use super::super::DartExtractor;
    use crate::tree_sitter::extract_tree_sitter;
    use ::shared::ExtractionResult;

    fn references_from(result: &ExtractionResult, owner_id: &str) -> Vec<String> {
        let mut names: Vec<_> = result
            .unresolved_references
            .iter()
            .filter(|r| r.from_node_id == owner_id && r.reference_kind.as_str() == "references")
            .map(|r| r.reference_name.clone())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn zit_a_field_type_is_its_class_reference() {
        let result = extract_tree_sitter("a.dart", "class Holder {\n  final Report report;\n  List<Entry> entries = [];\n}\n", &DartExtractor);
        let holder = &result.nodes.iter().find(|n| n.name == "Holder").unwrap().id;
        assert_eq!(references_from(&result, holder), ["Entry", "List", "Report"]);
    }

    #[test]
    fn zit_a_top_level_variable_type_is_the_file_reference() {
        let result = extract_tree_sitter("a.dart", "Report? current;\n", &DartExtractor);
        let file = &result.nodes.iter().find(|n| n.kind.as_str() == "file").unwrap().id;
        assert_eq!(references_from(&result, file), ["Report"]);
    }
}
