// codechi:test rit
use super::super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::named,
};
use super::test_support::Config;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use crate::tree_sitter::WalkSource;

fn config(
    language: Language,
    functions: &'static [&'static str],
    calls: &'static [&'static str],
) -> Config {
    Config {
        language,
        functions,
        methods: &["method_declaration"],
        classes: &["class_definition"],
        calls,
        hooks: Box::new(()),
        options: Default::default,
    }
}

fn fn_refs_from(result: &ExtractionResult, from: &str) -> Vec<(String, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == from && r.reference_kind == ReferenceKind::FunctionRef)
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

// Pinned (function-ref.ts flushFnRefCandidates, the `Scope::member` rule): a type-qualified method reference is
// flushed without a same-file definition, because the explicit `Type::` form names its own scope.
#[test]
fn recovery_u3_fn_ref_type_qualified_method_reference_flushes_without_a_local_definition() {
    let source = "class C { void f() { use(Other::run); } }";
    let result = extract_tree_sitter("test.java", source, &config(Language::Java, &["function_definition"], &["method_invocation"]));
    assert_eq!(
        fn_refs_from(&result, &named(&result, "f").id),
        [("Other::run".to_string(), 1, source.find("run").unwrap() as u32)]
    );
}

// Pinned (function-ref.ts flushFnRefCandidates: `classNames` for python, #1478): a same-file class used as a value
// passes the gate, so the registration of a class is captured.
#[test]
fn recovery_u3_fn_ref_python_same_file_class_used_as_a_value_passes_the_gate() {
    let source = "class Handler:\n    pass\n\ndef run():\n    register(Handler)\n";
    let result = extract_tree_sitter("test.py", source, &config(Language::Python, &["function_definition"], &["call"]));
    assert_eq!(
        fn_refs_from(&result, &named(&result, "run").id),
        [("Handler".to_string(), 5, 13)]
    );
}

// Pinned (function-ref.ts cFamilySpec ungatedModes {value,list} and flushFnRefCandidates `atFileScope`): a C
// file-scope initializer table skips the same-file gate, so an unknown callback name is still flushed.
#[test]
fn recovery_u3_fn_ref_c_file_scope_initializer_table_is_ungated() {
    let source = "int (*table[])(void) = { callback };\n";
    let result = extract_tree_sitter("test.c", source, &config(Language::C, &["function_definition"], &["call_expression"]));
    let file_id = result.nodes[0].id.clone();
    assert_eq!(
        fn_refs_from(&result, &file_id),
        [("callback".to_string(), 1, source.find("callback").unwrap() as u32)]
    );
}

// Pinned (function-ref.ts flushFnRefCandidates gate, same table inside a body): the same initializer list in a
// function body is gated, so an unknown name captures nothing.
#[test]
fn recovery_u3_fn_ref_c_body_initializer_table_is_gated_by_name() {
    // The pin names a C function by its `declarator` field's inner declarator (tree-sitter.ts 125-153); the plain
    // config has no such naming, so without this hook `run` is never a node.
    struct DeclaratorName;
    impl crate::tree_sitter::LanguageHooks for DeclaratorName {
        fn resolve_name(&self, node: ::tree_sitter::Node, source: &WalkSource<'_>) -> Option<String> {
            let declarator = node.child_by_field_name("declarator")?.child_by_field_name("declarator")?;
            (node.kind() == "function_definition").then(|| source.node_text(declarator).to_string())
        }
    }
    let source = "void run(void) { int (*table[])(void) = { callback }; }\n";
    let result = extract_tree_sitter(
        "test.c",
        source,
        &Config {
            hooks: Box::new(DeclaratorName),
            ..config(Language::C, &["function_definition"], &["call_expression"])
        },
    );
    let run: Vec<&str> = result.nodes.iter().filter(|n| n.name == "run").map(|n| n.id.as_str()).collect();
    assert_eq!(run.len(), 1, "run must be a node before its refs are read");
    assert!(fn_refs_from(&result, run[0]).is_empty());
}

// Pinned (function-ref.ts cFamilySpec addressOfOnly and flushFnRefCandidates): inside a C++ body a bare identifier
// argument qualifies only with an explicit `&`; the `&callback` form is the one kept.
#[test]
fn recovery_u3_fn_ref_cpp_body_argument_needs_an_explicit_address_of() {
    // The pin names a C++ function by its `declarator` field's inner declarator (tree-sitter.ts 125-153); the plain
    // config has no such naming, so without this hook neither `run` nor `callback` is a node.
    struct DeclaratorName;
    impl crate::tree_sitter::LanguageHooks for DeclaratorName {
        fn resolve_name(&self, node: ::tree_sitter::Node, source: &WalkSource<'_>) -> Option<String> {
            let declarator = node.child_by_field_name("declarator")?.child_by_field_name("declarator")?;
            (node.kind() == "function_definition").then(|| source.node_text(declarator).to_string())
        }
    }
    let source = "void run() { register_cb(callback); register_cb(&callback); }\nvoid callback() {}\n";
    let result = extract_tree_sitter(
        "test.cpp",
        source,
        &Config {
            hooks: Box::new(DeclaratorName),
            ..config(Language::Cpp, &["function_definition"], &["call_expression"])
        },
    );
    let run: Vec<&str> = result.nodes.iter().filter(|n| n.name == "run").map(|n| n.id.as_str()).collect();
    assert_eq!(run.len(), 1, "run must be a node before its refs are read");
    assert_eq!(
        fn_refs_from(&result, run[0]),
        [("callback".to_string(), 1, (source.find("&callback").unwrap() + 1) as u32)]
    );
}

// Pinned (function-ref.ts normalizeSpecial selector_expression, field and operand present, skipGate true): a Go
// value path `s.Handle` skips the name gate and keeps its receiver.
#[test]
fn recovery_u3_fn_ref_go_selector_value_skips_the_gate_and_keeps_its_receiver() {
    let source = "package p\nfunc run(s S) {\n\tregister(s.Handle)\n}\n";
    let result = extract_tree_sitter("test.go", source, &config(Language::Go, &["function_declaration"], &["call_expression"]));
    let line3 = source.lines().nth(2).unwrap();
    assert_eq!(
        fn_refs_from(&result, &named(&result, "run").id),
        [("s.Handle".to_string(), 3, line3.find("Handle").unwrap() as u32)]
    );
}

// Pinned (function-ref.ts normalizeSpecial call case for `method(:sym)`, flushFnRefCandidates gate): a Ruby method
// symbol is gated by name, so a same-file method passes and an unknown one captures nothing.
#[test]
fn recovery_u3_fn_ref_ruby_method_symbol_is_gated_by_its_name() {
    let source = "def run\n  register(method(:callback))\nend\ndef callback\nend\ndef other\n  register(method(:missing))\nend\n";
    let result = extract_tree_sitter("test.rb", source, &config(Language::Ruby, &["method"], &["call"]));
    let line2 = source.lines().nth(1).unwrap();
    assert_eq!(
        fn_refs_from(&result, &named(&result, "run").id),
        [("callback".to_string(), 2, line2.find(":callback").unwrap() as u32)]
    );
    assert!(fn_refs_from(&result, &named(&result, "other").id).is_empty());
}

#[test]
fn this_member_candidates_bypass_the_name_gate_but_generated_files_flush_nothing() {
    let source = "function run() { register(this.inherited); register(missing); }";
    let plain = extract_tree_sitter("test.ts", source, &CallableFixture::default());
    let refs: Vec<_> = plain
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::FunctionRef)
        .collect();
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].reference_name, "this.inherited");
    let generated = extract_tree_sitter("test.generated.ts", source, &CallableFixture::default());
    assert!(!generated
        .unresolved_references
        .iter()
        .any(|r| r.reference_kind == ReferenceKind::FunctionRef));
}
