use super::{calls, extract_tree_sitter, Language, NodeKind, TypeScriptExtractor, JS, TS};
#[test]
fn dotted_assignments_qualify_owners_and_generated_files_skip_owned_members() {
    let result = extract_tree_sitter("app.js", "app.api.store = { load() { return fetch2(); } };", &JS);
    assert!(result.nodes.iter().any(|n| n.qualified_name == "app.api.store"));
    assert_eq!(calls(&result, "load"), ["fetch2"]);
    for (path, source) in [
        ("app.min.js", "const api = { load() { return fetch2(); } };"),
        ("app.js", "Foo.prototype.api = { load() { return fetch2(); } };"),
        ("app.js", "app[key] = { load() { return fetch2(); } };"),
    ] {
        assert!(
            !extract_tree_sitter(path, source, &JS).nodes.iter().any(|n| n.name == "load"),
            "{source}"
        );
    }
}

#[test]
fn store_handlers_require_known_factories_and_prefer_query_functions() {
    for (factory, key, expected) in [
        ("defineStore", "actions", true),
        ("makeStore", "actions", false),
        ("defineStore", "state", false),
    ] {
        let source = format!("export const useCart = {factory}('cart', {{ {key}: {{ add() {{ return persist(); }} }} }});");
        let result = extract_tree_sitter("src/store.ts", &source, &TS);
        assert_eq!(
            result.nodes.iter().filter(|n| n.name == "add").count(),
            usize::from(expected),
            "{source}"
        );
        if expected {
            assert_eq!(calls(&result, "add"), ["persist"]);
        }
    }

    let source="export const api = createApi({ endpoints: (build) => ({ getPost: build.query({ query: () => other(), queryFn: () => fetchPost() }) }) });";
    let result = extract_tree_sitter("api.js", source, &JS);
    assert_eq!(calls(&result, "getPost"), ["fetchPost"]);
}

#[test]
fn memo_recognizes_uppercase_components_with_inline_or_imported_bodies() {
    let tsx = TypeScriptExtractor { language: Language::Tsx };
    for (name, body, expected) in [
        ("Card", "() => <div />", true),
        ("card", "() => <div />", false),
        ("Card", "Imported", true),
    ] {
        let source = format!("export const {name} = React.memo({body});");
        let result = extract_tree_sitter("src/Card.tsx", &source, &tsx);
        assert_eq!(
            result
                .nodes
                .iter()
                .any(|n| n.name == name && n.kind == NodeKind::Component && n.language == Language::Tsx),
            expected
        );
    }
}
