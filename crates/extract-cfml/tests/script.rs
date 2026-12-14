//! Test-only cfscript syntax access and extraction through the real grammar and the shared walker.

use extract_base::tree_sitter::extract_tree_sitter;
use extract_base_context::LanguageExtractor;
use ::shared_model::{EdgeKind, ExtractionResult, NodeKind, ReferenceKind, Visibility};
use extract_cfml::cfscript::CfscriptExtractor;

/// Parses `source` as cfscript and hands `f` the first node of `kind` in pre-order, with the source.
fn with_first<T>(source: &str, kind: &str, f: impl FnOnce(::tree_sitter::Node, &str) -> T) -> T {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&CfscriptExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if node.kind() == kind {
            return f(node, source);
        }
        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    panic!("no {kind} in {source}")
}

fn run(path: &str, source: &str) -> ExtractionResult {
    extract_tree_sitter(path, source, &CfscriptExtractor)
}

/// `(name, line)` of every reference of `kind`, in order.
fn refs(result: &ExtractionResult, kind: EdgeKind) -> Vec<(&str, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.as_str(), r.line))
        .collect()
}

use extract_base_context::MetadataHooks;
use extract_base_positions::WalkSource;

fn visibility(source: &str) -> Option<Visibility> {
    with_first(source, "function_declaration", |n, s| CfscriptExtractor.visibility_in(n, &WalkSource::utf8(s)))
}

#[test]
fn visibility_maps_each_cfml_access_modifier() {
    assert_eq!(visibility("public string function f() {}"), Some(Visibility::Public));
    assert_eq!(visibility("private void function g() {}"), Some(Visibility::Private));
    assert_eq!(visibility("package function h() {}"), Some(Visibility::Internal));
    assert_eq!(visibility("remote function i() {}"), Some(Visibility::Public));
    assert_eq!(visibility("function j() {}"), None);
}

#[test]
fn signature_is_the_parameter_list_as_written() {
    let got = with_first("function f(required string a, b=1) {}", "function_declaration", |n, s| {
        CfscriptExtractor.signature(n, &WalkSource::utf8(s))
    });
    assert_eq!(got.as_deref(), Some("(required string a, b=1)"));
}

#[test]
fn component_scope_includes_and_imports_are_import_nodes_with_references() {
    let source = "import com.foo.Bar;\ncomponent {\n include \"formlistshared.cfm\";\n include \"#v#\";\n}\n";
    let result = run("f.cfc", source);
    assert_eq!(refs(&result, EdgeKind::Imports), vec![("com.foo.Bar", 1), ("formlistshared.cfm", 3)]);
    let imports: Vec<&str> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
    assert_eq!(imports, vec!["com.foo.Bar", "formlistshared.cfm"]);
}

#[test]
fn extends_and_implements_attributes_are_references_from_the_component() {
    let result = run(
        "H.cfc",
        "component output=false EXTENDS=\"app.Base\"\n implements=\" IFoo , ,IBar\" {\n function run() {}\n}\n",
    );
    assert_eq!(refs(&result, EdgeKind::Extends), vec![("app.Base", 1)]);
    assert_eq!(refs(&result, EdgeKind::Implements), vec![("IFoo", 2), ("IBar", 2)]);
    let class = result.nodes.iter().find(|n| n.kind == NodeKind::Class).unwrap();
    let from_class = result.unresolved_references.iter().filter(|r| r.from_node_id == class.id).count();
    assert_eq!(from_class, 3);
}

#[test]
fn an_interface_extends_its_base() {
    let result = run("I.cfc", "interface extends=\"IBase\" {\n}\n");
    let interface = result.nodes.iter().find(|n| n.kind == NodeKind::Interface).unwrap();
    let extends: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ::shared_model::ReferenceKind::Edge(EdgeKind::Extends))
        .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str(), r.line, r.column))
        .collect();
    assert_eq!(extends, vec![(interface.id.as_str(), "IBase", 1, 18)]);
    let listed = run("I.cfc", "interface extends='IBase, IOther' {\n}\n");
    assert_eq!(refs(&listed, EdgeKind::Extends), vec![("IBase, IOther", 1)]);
}

#[test]
fn create_object_component_instantiates_and_other_types_stay_calls() {
    let result =
        run("p.cfs", "function f() {\n createObject(\"component\", \"a.B\");\n createObject(\"java\", \"j.K\");\n}\n");
    assert_eq!(refs(&result, EdgeKind::Instantiates), vec![("a.B", 2)]);
    assert_eq!(refs(&result, EdgeKind::Calls), vec![("createObject", 3)]);
}

#[test]
fn calls_on_constructed_components_and_scope_fields_keep_their_receivers() {
    let source = "function f() {\n createObject(\"a.B\").init();\n variables.svc.save(1);\n ARGUMENTS.repo.load();\n this.a.b.c();\n svc.run();\n}\n";
    let result = run("p.cfs", source);
    let calls = refs(&result, EdgeKind::Calls);
    assert!(calls.contains(&("a.B().init", 2)), "{calls:?}");
    assert!(calls.contains(&("variables.svc.save", 3)), "{calls:?}");
    assert!(calls.contains(&("ARGUMENTS.repo.load", 4)), "{calls:?}");
    assert!(calls.contains(&("c", 5)), "a scope chain longer than one field stays bare: {calls:?}");
    assert!(calls.contains(&("svc.run", 6)), "{calls:?}");
}

#[test]
fn named_component_arguments_must_be_static() {
    let code = r#"function f() {
        createObject(type="component", component="x.Y");
        createObject(component="x.Z");
        createObject(type=kind, component="dynamic.Type");
        createObject(type="java", component="j.K");
    }"#;
    assert_eq!(refs(&run("p.cfs", code), EdgeKind::Instantiates), [("x.Y", 2), ("x.Z", 3)]);
}
