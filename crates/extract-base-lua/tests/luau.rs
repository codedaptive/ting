// Luau walker cases from the fork at 4fdda779 (languages/luau.ts:16-36). They run the whole walker, so they are
// integration tests.
use ::shared::{ExtractionResult, Node};
use extract_base_lua::luau::LuauExtractor;
use extract_base_walker::extract_tree_sitter;

fn node<'a>(result: &'a ExtractionResult, name: &str) -> &'a Node {
    result
        .nodes
        .iter()
        .find(|n| n.qualified_name == name)
        .unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
}

#[test]
fn luau_module_preserves_imports_exported_aliases_and_typed_methods() {
    let source = "local Trove = require(script.Parent.Trove)\nfunction Signal.new(name: string): Signal\n return name\nend\n\
                  export type Vector = { x: number }\ntype Handler = (msg: string) -> boolean\n";
    let result = extract_tree_sitter("types.luau", source, &LuauExtractor);
    let vector = node(&result, "Vector");
    assert_eq!((vector.kind.as_str(), vector.language.as_str()), ("type_alias", "luau"));
    assert_eq!(vector.is_exported, Some(true));
    assert_eq!(node(&result, "Handler").is_exported, Some(false));
    let method = node(&result, "Signal::new");
    assert_eq!(method.kind.as_str(), "method");
    assert_eq!(method.signature.as_deref(), Some("(name: string): Signal"));
    let imports: Vec<_> = result
        .nodes
        .iter()
        .filter(|n| n.kind.as_str() == "import")
        .map(|n| n.name.as_str())
        .collect();
    assert_eq!(imports, ["Trove"]);
}
