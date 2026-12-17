// codechi:test rit
// Fork 4fdda779 languages/lua.ts:108-154: `require` calls become an import node and a scoped `imports` reference.
// They run the whole walker, so they are integration tests.
use super::LuaExtractor;
use crate::tree_sitter::extract_tree_sitter;
use ::shared::{EdgeKind, ExtractionResult, NodeKind, ReferenceKind};

mod integration {
    use super::*;

    fn walk(source: &str) -> ExtractionResult {
        extract_tree_sitter("src/m.lua", source, &LuaExtractor)
    }

    fn imports(result: &ExtractionResult) -> Vec<(&str, Option<&str>, u32, u32)> {
        result
            .nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Import)
            .map(|n| (n.name.as_str(), n.signature.as_deref(), n.start_line, n.start_column))
            .collect()
    }

    /// The `imports` references, each with whether it comes from the file node.
    fn import_refs(result: &ExtractionResult) -> Vec<(bool, &str, u32, u32)> {
        let file = result.nodes.iter().find(|n| n.kind == NodeKind::File).map(|n| n.id.as_str());
        result
            .unresolved_references
            .iter()
            .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports))
            .map(|r| (Some(r.from_node_id.as_str()) == file, r.reference_name.as_str(), r.line, r.column))
            .collect()
    }

    #[test]
    fn zit_a_bare_require_is_an_import_from_the_file_and_not_a_call() {
        let result = walk("require(\"net.http\")\n");
        assert_eq!(imports(&result), [("net.http", Some("require(\"net.http\")"), 1, 0)]);
        assert_eq!(import_refs(&result), [(true, "net.http", 1, 0)]);
        assert!(result.unresolved_references.iter().all(|r| r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)));
    }

    #[test]
    fn zit_each_require_in_a_local_declaration_is_an_import_at_its_call() {
        let result = walk("local a, b = require(\"a\"), require 'b'\n");
        assert_eq!(imports(&result), [("a", Some("require(\"a\")"), 1, 13), ("b", Some("require 'b'"), 1, 27)]);
        assert_eq!(import_refs(&result), [(true, "a", 1, 13), (true, "b", 1, 27)]);
    }

    #[test]
    fn zit_the_signature_is_the_first_hundred_utf16_units_of_the_call() {
        let module = "é".repeat(120);
        let result = walk(&format!("require(\"{module}\")\n"));
        let expected = format!("require(\"{}", "é".repeat(91));
        assert_eq!(imports(&result)[0].1, Some(expected.as_str()));
    }

    #[test]
    fn zit_other_calls_make_no_import() {
        let result = walk("print(\"x\")\nlocal s = socket.connect(\"h\")\n");
        assert!(imports(&result).is_empty());
        assert!(import_refs(&result).is_empty());
    }
}
