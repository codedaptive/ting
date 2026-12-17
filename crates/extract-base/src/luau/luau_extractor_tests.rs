// codechi:test rit
// Luau walker cases from the fork at 4fdda779 (languages/luau.ts:16-36). They run the whole walker, so they are
// integration tests.
use super::LuauExtractor;
use crate::tree_sitter::extract_tree_sitter;
use ::shared::{ExtractionResult, Node};

mod integration {
    use super::*;

    fn node<'a>(result: &'a ExtractionResult, name: &str) -> &'a Node {
        result.nodes.iter().find(|n| n.qualified_name == name)
            .unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
    }

    #[test]
    fn zit_type_definitions_are_type_aliases_exported_only_with_export() {
        let source = "export type Vector = { x: number }\ntype Handler = (msg: string) -> boolean\n";
        let result = extract_tree_sitter("types.luau", source, &LuauExtractor);
        let vector = node(&result, "Vector");
        assert_eq!((vector.kind.as_str(), vector.language.as_str()), ("type_alias", "luau"));
        assert_eq!(vector.is_exported, Some(true));
        assert_eq!(node(&result, "Handler").is_exported, Some(false));
    }

    #[test]
    fn zit_a_typed_method_is_signed_with_its_return_type() {
        let source = "function Signal.new(name: string): Signal\n\treturn name\nend\n";
        let result = extract_tree_sitter("signal.luau", source, &LuauExtractor);
        let method = node(&result, "Signal::new");
        assert_eq!(method.kind.as_str(), "method");
        assert_eq!(method.signature.as_deref(), Some("(name: string): Signal"));
    }

    #[test]
    fn zit_a_require_is_an_import_as_in_lua() {
        let result = extract_tree_sitter("init.luau", "local Trove = require(script.Parent.Trove)\n", &LuauExtractor);
        let imports: Vec<_> = result.nodes.iter().filter(|n| n.kind.as_str() == "import").map(|n| n.name.as_str()).collect();
        assert_eq!(imports, ["Trove"]);
    }
}
