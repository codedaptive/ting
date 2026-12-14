use extract_base::{javascript::JavaScriptExtractor, typescript::TypeScriptExtractor};
use extract_base::tree_sitter::extract_tree_sitter;
use shared_model::{EdgeKind, ExtractionResult, Language, NodeKind, ReferenceKind};

const TS: TypeScriptExtractor = TypeScriptExtractor {
    language: Language::Typescript,
};
const JS: JavaScriptExtractor = JavaScriptExtractor {
    language: Language::Javascript,
};

fn calls<'a>(result: &'a ExtractionResult, name: &str) -> Vec<&'a str> {
    let owner = result.nodes.iter().find(|n| n.name == name).unwrap();
    result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == owner.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name.as_str())
        .collect()
}

#[test]
fn callable_fields_and_parameter_defaults_own_their_calls_in_source_order() {
    let source = "class Shop { cost = 1; pay = wrap(() => debit()); refund = function() { credit(); }; open() {} }";
    for result in [
        extract_tree_sitter("shop.js", source, &JS),
        extract_tree_sitter("shop.ts", source, &TS),
    ] {
        let members: Vec<_> = result
            .nodes
            .iter()
            .filter(|n| matches!(n.kind, NodeKind::Method | NodeKind::Property))
            .map(|n| (n.name.as_str(), n.kind))
            .collect();
        assert_eq!(
            members,
            [
                ("cost", NodeKind::Property),
                ("pay", NodeKind::Method),
                ("refund", NodeKind::Method),
                ("open", NodeKind::Method)
            ]
        );
        assert_eq!(calls(&result, "pay"), ["debit"]);
        assert_eq!(calls(&result, "refund"), ["credit"]);
    }

    let source =
        "function run([x = first(), ...rest] = list(), { item = make(), [key()]: other = last() } = object()) { done(); }";
    let result = extract_tree_sitter("test.ts", source, &TS);
    assert_eq!(
        calls(&result, "run"),
        ["first", "list", "make", "key", "last", "object", "done"]
    );
}

#[test]
fn imports_keep_the_statement_and_reject_an_empty_module() {
    let source = "import {foo as bar} from 'tools'; import '';";
    for result in [
        extract_tree_sitter("app.js", source, &JS),
        extract_tree_sitter("app.ts", source, &TS),
    ] {
        let imports: Vec<_> = result
            .nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Import)
            .map(|n| (n.name.as_str(), n.signature.as_deref()))
            .collect();
        assert_eq!(imports, [("tools", Some("import {foo as bar} from 'tools';"))]);
        assert!(result
            .unresolved_references
            .iter()
            .any(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports) && r.reference_name == "bar"));
    }
}

#[test]
fn ambient_modules_supply_functions_only_in_declaration_files() {
    let source = "declare module 'tools' { export function call(): void; }";
    for (path, expected) in [("api.d.ts", true), ("api.D.MTS", true), ("api.ts", false)] {
        let result = extract_tree_sitter(path, source, &TS);
        assert_eq!(
            result.nodes.iter().any(|n| n.name == "call" && n.kind == NodeKind::Function),
            expected,
            "{path}"
        );
    }
}

#[path = "declarations/objects.rs"]
mod objects;
