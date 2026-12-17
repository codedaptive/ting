// codechi:test rit
use super::{test_support::*, LanguageExtractor, LanguageHooks, WalkerOptions};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

struct Receiver;
impl LanguageHooks for Receiver {
    fn receiver_type(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some("Owner".into())
    }
}
#[test]
fn receiver_methods_have_both_file_and_owning_type_containment() {
    let result = run(
        // In an impl: Rust takes the owning type through the enclosing impl_item (4fdda779 tree-sitter.ts:2884-2911).
        "struct Owner {} impl Owner { fn go() { target(); } }",
        &Config {
            structs: &["struct_item"],
            hooks: Box::new(Receiver),
            ..Default::default()
        },
    );
    let method = named(&result, "go");
    assert_eq!(
        (method.kind, &*method.qualified_name),
        (NodeKind::Method, "Owner::go")
    );
    assert!(result
        .edges
        .iter()
        .any(|e| e.source == named(&result, "Owner").id && e.target == method.id));
    assert_eq!(refs(&result, &method.id), ["target"]);
}
#[test]
fn top_level_methods_without_receivers_use_the_configured_method_kind() {
    let result = run(
        "fn go() {}",
        &Config {
            functions: &[],
            methods: &["function_item"],
            options: || WalkerOptions {
                methods_are_top_level: true,
                ..Default::default()
            },
            ..Default::default()
        },
    );
    assert_eq!(named(&result, "go").kind, NodeKind::Method);
}
struct TypescriptFields {
    functions: &'static [&'static str],
    params: &'static str,
    returns: &'static str,
}
impl LanguageExtractor for TypescriptFields {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("typescript").expect("typescript grammar")
    }
    fn language(&self) -> Language {
        Language::Typescript
    }
    fn function_types(&self) -> &'static [&'static str] {
        self.functions
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
    fn params_field(&self) -> &'static str {
        self.params
    }
    fn return_field(&self) -> &'static str {
        self.returns
    }
}
#[test]
fn configured_param_and_return_fields_supply_callable_owned_type_references() {
    let source = "function run(input: Input, count: number): Output {\n    return helper();\n}";
    let fields = TypescriptFields {
        functions: &["function_declaration"],
        params: "parameters",
        returns: "return_type",
    };
    let result = super::extract_tree_sitter("src/test.ts", source, &fields);
    let mut types: Vec<(&str, u32, u32)> = result
        .unresolved_references
        .iter()
        .filter(|r| {
            r.from_node_id == named(&result, "run").id
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::References)
        })
        .map(|r| (r.reference_name.as_str(), r.line, r.column))
        .collect();
    // The return annotation can be reported through both the return field and the direct annotation child.
    types.sort();
    types.dedup();
    assert_eq!(types, [("Input", 1, 20), ("Output", 1, 43)]);

    let misnamed = TypescriptFields {
        params: "parameter_list_missing",
        ..fields
    };
    let result = super::extract_tree_sitter("src/test.ts", source, &misnamed);
    assert!(!result
        .unresolved_references
        .iter()
        .any(|r| r.reference_name == "Input"));
}
#[test]
fn parameter_default_calls_walk_once_under_their_function_and_bodiless_signatures_walk_none() {
    let source = "function run(x = wrap(init()), { [key()]: v = make() } = fallback()) {\n    done();\n}\nfunction ambient(z = init());";
    let fields = TypescriptFields {
        functions: &["function_declaration", "function_signature"],
        params: "parameters",
        returns: "return_type",
    };
    let result = super::extract_tree_sitter("src/test.ts", source, &fields);
    let mut names = refs(&result, &named(&result, "run").id);
    names.sort();
    assert_eq!(names, ["done", "fallback", "init", "key", "make", "wrap"]);
    assert!(refs(&result, &named(&result, "ambient").id).is_empty());
    let calls = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .count();
    assert_eq!(calls, 6);
}
#[test]
fn anonymous_arrow_parameter_defaults_keep_their_calls_on_the_binding() {
    let source = "const arrow = (y = pick()) => {\n    done();\n};";
    let fields = TypescriptFields {
        functions: &["arrow_function"],
        params: "parameters",
        returns: "return_type",
    };
    let result = super::extract_tree_sitter("src/test.ts", source, &fields);
    let mut names = refs(&result, &named(&result, "arrow").id);
    names.sort();
    assert_eq!(names, ["done", "pick"]);
}
#[test]
fn an_unowned_named_function_under_a_pair_key_keeps_its_own_name() {
    let result = super::extract_tree_sitter(
        "src/test.ts",
        "consume({ alias: function actual() { target(); } });",
        &super::callable_test_support::CallableFixture::default(),
    );
    let names: Vec<&str> = result.nodes.iter().map(|n| n.name.as_str()).collect();
    assert!(names.contains(&"actual"), "{names:?}");
    assert_eq!(refs(&result, &named(&result, "actual").id), ["target"]);
}

struct RustImplReceiver;
impl LanguageHooks for RustImplReceiver {
    fn receiver_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let name = node.child_by_field_name("name")?;
        (source.node_text(name) == "run").then(|| "Owner".to_owned())
    }
}

#[test]
fn r18_5_rust_method_owner_is_not_an_earlier_functions_namesake() {
    let native = native_fixture::Native {
        functions: &["function_item"],
        structs: &["struct_item"],
        walker_options: || WalkerOptions { allow_bodiless_struct: true, ..Default::default() },
        hooks: Box::new(RustImplReceiver),
        ..native_fixture::Native::bound("rust", Language::Rust)
    };
    let source = "fn early() {\n struct Owner;\n}\nstruct Owner;\nimpl T for Owner {\n fn run(&self) {}\n}\n";
    let result = super::extract_tree_sitter("src/lib.rs", source, &native);
    let owners: Vec<_> = result.nodes.iter().filter(|n| n.name == "Owner" && n.kind == NodeKind::Struct).collect();
    assert_eq!(owners.len(), 2);
    let method = result.nodes.iter().find(|n| n.name == "run" && n.kind == NodeKind::Method).unwrap();
    let owns = |id: &str| result.edges.iter().any(|edge| edge.kind == EdgeKind::Contains && edge.source == id && edge.target == method.id);
    assert!(!owns(&owners[0].id));
    assert!(owns(&owners[1].id));
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "declarations/recovery_u2_qualified.rs"]
mod recovery_u2_qualified;
#[path = "declarations/recovery_u2_react.rs"]
mod recovery_u2_react;
