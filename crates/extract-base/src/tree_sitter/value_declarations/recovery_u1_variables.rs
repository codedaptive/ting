// codechi:test zit
//! Recovery U1, variables: the per-language declaration branches of the pinned variable extractor (assignments, Go
//! groups, Lua functions and tables, Swift properties, C declarators, Rust associated constants), asserted through the
//! entry point with each language's own grammar.

use super::native_fixture::{ExportAncestor, Native};
use super::observe::{all_refs, extract_checked, kinds_named, node_named, nodes_named, refs_from};
use crate::tree_sitter::MetadataHooks;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

/// The pinned TypeScript `isConst` reads the declaration's `const` keyword.
struct ConstKeyword;

impl MetadataHooks for ConstKeyword {
    fn is_const(&self, node: Node) -> bool {
        node.child(0).is_some_and(|c| c.kind() == "const")
    }
}

/// Test-only export flag supplied for every declaration, exported or not.
struct AlwaysExported;

impl MetadataHooks for AlwaysExported {
    fn is_exported(&self, _node: Node, _source: &WalkSource<'_>) -> Option<bool> {
        Some(true)
    }
}

/// Test-only signature hook: every callable it sees is signed by the same text.
struct HookedSignature;

impl MetadataHooks for HookedSignature {
    fn signature(&self, _node: Node, _source: &WalkSource<'_>) -> Option<String> {
        Some("(hooked)".to_string())
    }
}

#[test]
fn recovery_u1_js_function_expression_initializer_is_a_function_owning_its_calls() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "const run = function () { return go(); };", &native);
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

#[test]
fn recovery_u1_js_destructured_pattern_default_calls_belong_to_the_enclosing_scope() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "const { a = make() } = src;", &native);
    assert!(kinds_named(&result, "a").is_empty());
    assert_eq!(refs_from(&result, "test.js", EdgeKind::Calls), ["make"]);
}

#[test]
fn recovery_u1_typescript_exported_rtk_hook_binding_is_an_exported_generated_function() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    native.metadata = Box::new(ExportAncestor);
    let result = extract_checked(
        "src/api.ts",
        "export const { useGetPostQuery } = api;",
        &native,
    );
    assert_eq!(
        node_named(&result, "useGetPostQuery").map(|n| (n.kind, n.is_exported, n.signature.as_deref())),
        Some((NodeKind::Function, Some(true), Some("= RTK Query generated hook")))
    );
}

#[test]
fn recovery_u1_python_assignment_is_a_variable_signed_by_its_right_hand_side() {
    let mut native = Native::new("python", Language::Python);
    native.variables = &["assignment"];
    native.calls = &["call"];
    let result = extract_checked("src/app.py", "x = make()\n", &native);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Variable, Some("= make()"))]);
    assert_eq!(refs_from(&result, "x", EdgeKind::Calls), ["make"]);
}

#[test]
fn recovery_u1_ruby_constant_assignment_is_a_variable_signed_by_its_right_hand_side() {
    let mut native = Native::new("ruby", Language::Ruby);
    native.variables = &["assignment"];
    let result = extract_checked("src/app.rb", "MAX = compute()\n", &native);
    assert_eq!(nodes_named(&result, "MAX"), vec![(NodeKind::Variable, Some("= compute()"))]);
}

#[test]
fn recovery_u1_go_grouped_var_specs_each_become_a_variable_with_its_value_signature() {
    let mut native = Native::new("go", Language::Go);
    native.variables = &["var_declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked(
        "src/app.go",
        "package p\n\nvar (\n\ta = 1\n\tb = f()\n)\n",
        &native,
    );
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Variable, Some("= 1"))]);
    assert_eq!(nodes_named(&result, "b"), vec![(NodeKind::Variable, Some("= f()"))]);
    assert_eq!(refs_from(&result, "b", EdgeKind::Calls), ["f"]);
}

#[test]
fn recovery_u1_lua_dotted_assignment_of_a_function_is_a_method_owning_its_calls() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "M.run = function() return h() end\n", &native);
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Method]);
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["h"]);
}

#[test]
fn recovery_u1_lua_table_constructor_functions_recurse_with_the_extended_receiver() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked(
        "src/app.lua",
        "M = { sub = { go = function() return k() end } }\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "go"), [NodeKind::Method]);
    assert_eq!(refs_from(&result, "go", EdgeKind::Calls), ["k"]);
}

#[test]
fn recovery_u1_lua_bracketed_string_key_names_the_table_function() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked(
        "src/app.lua",
        "M = { [\"run\"] = function() return h() end }\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Method]);
}

#[test]
fn recovery_u1_lua_dynamic_bracketed_identifier_key_mints_no_function() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked(
        "src/app.lua",
        "M = { [k] = function() return h() end }\n",
        &native,
    );
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Method));
}

#[test]
fn recovery_u1_swift_let_is_a_constant_and_a_computed_property_mints_nothing() {
    let mut native = Native::new("swift", Language::Swift);
    native.variables = &["property_declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked(
        "src/app.swift",
        "let a = make()\nvar c: Int { return 1 }\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "a"), [NodeKind::Constant]);
    assert!(kinds_named(&result, "c").is_empty());
}

#[test]
fn recovery_u1_c_declarators_accept_initialized_names_and_reject_bare_names_and_prototypes() {
    let mut native = Native::new("c", Language::C);
    native.variables = &["declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked(
        "src/app.c",
        "int x = f();\nint y;\nint g(void);\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "x"), [NodeKind::Variable]);
    assert!(kinds_named(&result, "y").is_empty());
    assert!(kinds_named(&result, "g").is_empty());
}

#[test]
fn recovery_u1_rust_associated_const_is_qualified_by_its_impl_owner() {
    let mut native = Native::new("rust", Language::Rust);
    native.variables = &["const_item"];
    let result = extract_checked(
        "src/app.rs",
        "struct S;\nimpl S { const K: i32 = 1; }\n",
        &native,
    );
    assert_eq!(
        node_named(&result, "K").map(|n| (n.kind, n.qualified_name.as_str())),
        Some((NodeKind::Variable, "S::K"))
    );
}

#[test]
fn recovery_u1_typescript_variable_without_an_annotation_references_no_type() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.ts", "let plain = 1;", &native);
    assert_eq!(refs_from(&result, "plain", EdgeKind::References), Vec::<&str>::new());
}

#[test]
fn recovery_u1_go_function_local_short_declaration_mints_no_variable() {
    let mut native = Native::new("go", Language::Go);
    native.functions = &["function_declaration"];
    native.variables = &["short_var_declaration"];
    let result = extract_checked(
        "src/app.go",
        "package p\n\nfunc f() {\n\tx, y := 1, g()\n\t_, _ = x, y\n}\n",
        &native,
    );
    assert!(kinds_named(&result, "x").is_empty());
    assert!(kinds_named(&result, "y").is_empty());
}

#[test]
fn recovery_u1_c_file_scope_pointer_declarator_is_a_variable() {
    let mut native = Native::new("c", Language::C);
    native.variables = &["declaration"];
    let result = extract_checked("src/app.c", "int *p;\n", &native);
    assert_eq!(kinds_named(&result, "p"), [NodeKind::Variable]);
}

#[test]
fn recovery_u1_c_function_local_declaration_mints_no_variable() {
    let mut native = Native::new("c", Language::C);
    native.functions = &["function_definition"];
    native.variables = &["declaration"];
    let result = extract_checked("src/app.c", "void h(void) { int local = 1; }\n", &native);
    assert!(kinds_named(&result, "local").is_empty());
}

#[test]
fn recovery_u1_python_tuple_target_mints_no_symbol_and_walks_its_value_at_file_scope() {
    let mut native = Native::new("python", Language::Python);
    native.variables = &["assignment"];
    native.calls = &["call"];
    let result = extract_checked("src/app.py", "a, b = f(), g()\n", &native);
    assert!(kinds_named(&result, "a").is_empty());
    assert!(kinds_named(&result, "b").is_empty());
    assert_eq!(refs_from(&result, "app.py", EdgeKind::Calls), ["f", "g"]);
}

#[test]
fn recovery_u1_lua_table_non_field_children_are_skipped_and_named_fields_extracted() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked(
        "src/app.lua",
        "M = { function() return h() end, sub = function() return k() end }\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "sub"), [NodeKind::Method]);
}

#[test]
fn recovery_u1_lua_bare_identifier_assignment_of_a_function_is_a_function() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "run = function() return h() end\n", &native);
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["h"]);
}

#[test]
fn recovery_u1_lua_string_bracket_key_assignment_is_a_method() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "M[\"run\"] = function() return h() end\n", &native);
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Method]);
}

#[test]
fn recovery_u1_lua_numeric_bracket_key_assignment_mints_no_method() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "M[1] = function() return h() end\n", &native);
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Method));
}

#[test]
fn recovery_u1_python_annotated_assignment_references_no_type() {
    let mut native = Native::new("python", Language::Python);
    native.variables = &["assignment"];
    native.calls = &["call"];
    let result = extract_checked("src/app.py", "x: Foo = make()\n", &native);
    assert!(refs_from(&result, "x", EdgeKind::References).is_empty());
}

// tree-sitter.ts:3925-3926: an absent isConst hook defaults to false, so `const` alone makes a variable.
#[test]
fn guard_recovery_u1_js_const_without_const_metadata_is_a_variable() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "const a = 1;", &native);
    assert_eq!(kinds_named(&result, "a"), [NodeKind::Variable]);
}

// tree-sitter.ts:3925-3926: the isConst hook decides constant versus variable.
#[test]
fn guard_recovery_u1_js_const_metadata_makes_a_constant_and_let_a_variable() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    native.metadata = Box::new(ConstKeyword);
    let result = extract_checked("src/test.ts", "const a = 1;\nlet b = 2;", &native);
    assert_eq!(kinds_named(&result, "a"), [NodeKind::Constant]);
    assert_eq!(kinds_named(&result, "b"), [NodeKind::Variable]);
}

// tree-sitter.ts:3928: an absent isExported hook defaults to false, which the declaration carries explicitly.
#[test]
fn guard_recovery_u1_js_declaration_without_export_metadata_is_not_exported() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.ts", "const a = 1;", &native);
    assert_eq!(node_named(&result, "a").and_then(|n| n.is_exported), Some(false));
}

// tree-sitter.ts:3971-3972: an absent value gives no preview and no signature.
#[test]
fn guard_recovery_u1_js_declaration_without_an_initializer_has_no_signature() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "let a;", &native);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Variable, None)]);
}

// tree-sitter.ts:3971-3972: a 100-character preview reaches the inclusive limit and takes an ellipsis.
#[test]
fn guard_recovery_u1_js_initializer_of_one_hundred_characters_gets_an_ellipsis() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let value = format!("'{}'", "a".repeat(98));
    let signature = format!("= {value}...");
    let result = extract_checked("src/test.js", &format!("const a = {value};"), &native);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Variable, Some(signature.as_str()))]);
}

// tree-sitter.ts:3971-3972: a 99-character preview stays under the limit and takes no ellipsis.
#[test]
fn guard_recovery_u1_js_initializer_of_ninety_nine_characters_gets_no_ellipsis() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let value = format!("'{}'", "a".repeat(97));
    let signature = format!("= {value}");
    let result = extract_checked("src/test.js", &format!("const a = {value};"), &native);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Variable, Some(signature.as_str()))]);
}

// tree-sitter.ts:3936-3938: only variable_declarator children are read; a comment child is skipped.
#[test]
fn guard_recovery_u1_js_only_variable_declarators_are_extracted_from_a_declaration() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "const /* note */ a = 1, b = 2;", &native);
    assert_eq!(kinds_named(&result, "a"), [NodeKind::Variable]);
    assert_eq!(kinds_named(&result, "b"), [NodeKind::Variable]);
}

// tree-sitter.ts:3949-3961: an array pattern mints nothing but its declarator is walked under the enclosing scope.
#[test]
fn guard_recovery_u1_js_array_pattern_default_calls_belong_to_the_enclosing_scope() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "const [a = make()] = src;", &native);
    assert!(kinds_named(&result, "a").is_empty());
    assert_eq!(refs_from(&result, "test.js", EdgeKind::Calls), ["make"]);
}

// tree-sitter.ts:3961: the loop continues after a pattern declarator.
#[test]
fn guard_recovery_u1_js_declarator_after_a_pattern_is_still_extracted() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "const { a = make() } = src;\nconst b = 1;", &native);
    assert_eq!(kinds_named(&result, "b"), [NodeKind::Variable]);
    assert_eq!(refs_from(&result, "test.js", EdgeKind::Calls), ["make"]);
}

// tree-sitter.ts:3965-3967: the loop continues after a callable declarator.
#[test]
fn guard_recovery_u1_js_declarator_after_a_callable_is_still_extracted() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "const run = () => go(), next = 2;", &native);
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Function]);
    assert_eq!(kinds_named(&result, "next"), [NodeKind::Variable]);
}

// tree-sitter.ts:3965-3966: a generator_function initializer is extracted as a function.
#[test]
fn guard_recovery_u1_js_generator_initializer_is_a_function_owning_its_calls() {
    let mut native = Native::new("javascript", Language::Javascript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.js", "const run = function* () { return go(); };", &native);
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["go"]);
}

// tree-sitter.ts:3950: RTK hook bindings need a bare identifier right side.
#[test]
fn guard_recovery_u1_js_destructure_of_a_call_result_mints_no_rtk_hook() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    native.metadata = Box::new(ExportAncestor);
    let result = extract_checked("src/api.ts", "export const { useGetPostQuery } = make();", &native);
    assert!(kinds_named(&result, "useGetPostQuery").is_empty());
}

// tree-sitter.ts:3950-3952: a destructured name off the hook convention mints no binding.
#[test]
fn guard_recovery_u1_js_destructure_of_a_non_hook_name_mints_no_rtk_hook() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    native.metadata = Box::new(ExportAncestor);
    let result = extract_checked("src/api.ts", "export const { getPost } = api;", &native);
    assert!(kinds_named(&result, "getPost").is_empty());
}

// tree-sitter.ts:4002-4003: the annotation pass keeps duplicate type references in order.
#[test]
fn guard_recovery_u1_typescript_annotation_keeps_duplicate_type_references() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.variables = &["lexical_declaration"];
    let result = extract_checked("src/test.ts", "const a: Foo | Foo = x;", &native);
    assert_eq!(refs_from(&result, "a", EdgeKind::References), ["Foo", "Foo"]);
}

// tree-sitter.ts:4127, 4146-4148: an attribute target mints nothing and the right side is walked at file scope.
#[test]
fn recovery_u1_python_attribute_target_mints_no_symbol_and_walks_its_value_at_file_scope() {
    let mut native = Native::new("python", Language::Python);
    native.variables = &["assignment"];
    native.calls = &["call"];
    let result = extract_checked("src/app.py", "obj.attr = make()\n", &native);
    assert!(kinds_named(&result, "attr").is_empty());
    assert_eq!(refs_from(&result, "app.py", EdgeKind::Calls), ["make"]);
}

// tree-sitter.ts:4122, 4131-4132: with no `right` field the right side falls back to the second named child,
// which for `x: int` is the `type` node, so the preview is the annotation.
#[test]
fn recovery_u1_python_annotation_without_a_value_is_signed_by_its_type_as_the_second_named_child() {
    let mut native = Native::new("python", Language::Python);
    native.variables = &["assignment"];
    native.calls = &["call"];
    let result = extract_checked("src/app.py", "x: int\n", &native);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Variable, Some("= int"))]);
}

// tree-sitter.ts:4131-4132: a 100-character right side takes an ellipsis.
#[test]
fn recovery_u1_python_assignment_signature_adds_an_ellipsis_at_one_hundred_characters() {
    let mut native = Native::new("python", Language::Python);
    native.variables = &["assignment"];
    native.calls = &["call"];
    let value = format!("'{}'", "a".repeat(98));
    let signature = format!("= {value}...");
    let result = extract_checked("src/app.py", &format!("x = {value}\n"), &native);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Variable, Some(signature.as_str()))]);
}

// tree-sitter.ts:4146: only Python walks the right side here; Ruby records no call.
#[test]
fn guard_recovery_u1_ruby_assignment_does_not_execute_its_initializer() {
    let mut native = Native::new("ruby", Language::Ruby);
    native.variables = &["assignment"];
    native.calls = &["call"];
    let result = extract_checked("src/app.rb", "MAX = compute()\n", &native);
    assert!(all_refs(&result, EdgeKind::Calls).is_empty());
}

// tree-sitter.ts:4146-4149: a tuple target pushes nothing, so the next assignment owns its own call.
#[test]
fn recovery_u1_python_tuple_target_does_not_disturb_the_next_sibling_owner() {
    let mut native = Native::new("python", Language::Python);
    native.variables = &["assignment"];
    native.calls = &["call"];
    let result = extract_checked("src/app.py", "a, b = f(), g()\nx = h()\n", &native);
    assert_eq!(refs_from(&result, "x", EdgeKind::Calls), ["h"]);
    assert_eq!(refs_from(&result, "app.py", EdgeKind::Calls), ["f", "g"]);
}

// tree-sitter.ts:4172: const_declaration makes constants, var_declaration variables.
#[test]
fn recovery_u1_go_const_declaration_creates_a_constant_and_var_a_variable() {
    let mut native = Native::new("go", Language::Go);
    native.variables = &["var_declaration", "const_declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked("src/app.go", "package p\n\nconst K = 1\nvar V = 2\n", &native);
    assert_eq!(nodes_named(&result, "K"), vec![(NodeKind::Constant, Some("= 1"))]);
    assert_eq!(nodes_named(&result, "V"), vec![(NodeKind::Variable, Some("= 2"))]);
}

// tree-sitter.ts:4158-4159: only var_spec/const_spec children of the flattened list are specs.
#[test]
fn recovery_u1_go_grouped_var_comments_are_not_specs() {
    let mut native = Native::new("go", Language::Go);
    native.variables = &["var_declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked("src/app.go", "package p\n\nvar (\n\t// note\n\ta = 1\n)\n", &native);
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Variable).count(), 1);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Variable, Some("= 1"))]);
}

// tree-sitter.ts:4173: a spec's own docstring wins; one without keeps the group's.
#[test]
fn recovery_u1_go_group_spec_docstring_overrides_the_group_docstring() {
    let mut native = Native::new("go", Language::Go);
    native.variables = &["var_declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked(
        "src/app.go",
        "package p\n\n// group doc\nvar (\n\t// spec doc\n\ta = 1\n\tb = 2\n)\n",
        &native,
    );
    assert_eq!(node_named(&result, "a").map(|n| n.docstring.as_deref()), Some(Some("spec doc")));
    assert_eq!(node_named(&result, "b").map(|n| n.docstring.as_deref()), Some(Some("group doc")));
}

// tree-sitter.ts:4166-4168: a two-child spec previews its last child, here the type.
#[test]
fn recovery_u1_go_typed_spec_without_a_value_previews_its_type() {
    let mut native = Native::new("go", Language::Go);
    native.variables = &["var_declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked("src/app.go", "package p\n\nvar (\n\tx int\n)\n", &native);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Variable, Some("= int"))]);
}

// tree-sitter.ts:4164-4168: only the first named child names the spec; the last child is the preview.
#[test]
fn recovery_u1_go_multi_binding_spec_mints_its_first_name_with_the_value_list_preview() {
    let mut native = Native::new("go", Language::Go);
    native.variables = &["var_declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked("src/app.go", "package p\n\nvar (\n\ta, b = 1, 2\n)\n", &native);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Variable, Some("= 1, 2"))]);
    assert!(kinds_named(&result, "b").is_empty());
}

// tree-sitter.ts:4167-4168: a 100-character spec value takes an ellipsis.
#[test]
fn recovery_u1_go_grouped_spec_initializer_of_one_hundred_characters_gets_an_ellipsis() {
    let mut native = Native::new("go", Language::Go);
    native.variables = &["var_declaration"];
    native.calls = &["call_expression"];
    let value = format!("\"{}\"", "a".repeat(98));
    let signature = format!("= {value}...");
    let result = extract_checked("src/app.go", &format!("package p\n\nvar (\n\ts = {value}\n)\n"), &native);
    assert_eq!(nodes_named(&result, "s"), vec![(NodeKind::Variable, Some(signature.as_str()))]);
}

// tree-sitter.ts:4222, 4232-4234, 4401-4405: a local function value is a function walking its body.
#[test]
fn recovery_u1_lua_local_function_assignment_is_a_function_owning_its_calls() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["variable_declaration"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "local run = function() return h() end\n", &native);
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["h"]);
}

// tree-sitter.ts:4222-4227, 4245-4247: a local's value is its preview.
#[test]
fn recovery_u1_lua_local_value_is_a_variable_signed_by_its_value() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["variable_declaration"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "local x = 1\n", &native);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Variable, Some("= 1"))]);
}

// tree-sitter.ts:4222-4226: with no assignment child and no expression list there are no values.
#[test]
fn recovery_u1_lua_local_names_without_values_are_variables_with_no_signature() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["variable_declaration"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "local a, b\n", &native);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Variable, None)]);
    assert_eq!(nodes_named(&result, "b"), vec![(NodeKind::Variable, None)]);
}

// tree-sitter.ts:4227-4235: targets pair with values by index.
#[test]
fn recovery_u1_lua_multiple_locals_pair_targets_and_values_by_index() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["variable_declaration"];
    native.calls = &["function_call"];
    let result = extract_checked(
        "src/app.lua",
        "local a, run = 1, function() return h() end\n",
        &native,
    );
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Variable, Some("= 1"))]);
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["h"]);
}

// tree-sitter.ts:4227-4230, 4361-4371: a dynamic bracket target is skipped without shifting the pairing.
#[test]
fn recovery_u1_lua_invalid_target_is_skipped_and_its_value_stays_paired_by_index() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked(
        "src/app.lua",
        "M[k], run = 1, function() return h() end\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "run"), [NodeKind::Function]);
    assert_eq!(refs_from(&result, "run", EdgeKind::Calls), ["h"]);
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Method));
}

// tree-sitter.ts:4243: a dotted target mints no standalone variable.
#[test]
fn guard_recovery_u1_lua_dotted_value_assignment_mints_no_standalone_variable() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "M.count = 1\n", &native);
    assert!(kinds_named(&result, "count").is_empty());
}

// tree-sitter.ts:4243: a bare assignment_statement mints no standalone variable.
#[test]
fn guard_recovery_u1_lua_bare_assignment_statement_mints_no_standalone_variable() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "count = 1\n", &native);
    assert!(kinds_named(&result, "count").is_empty());
}

// tree-sitter.ts:4369-4371, 4380-4383: an empty string key has no content, so the target is null.
#[test]
fn guard_recovery_u1_lua_empty_string_key_assignment_mints_no_method() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "M[\"\"] = function() return h() end\n", &native);
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Method));
}

// tree-sitter.ts:4416-4417, 4380-4383: an empty string field key names nothing.
#[test]
fn guard_recovery_u1_lua_table_empty_string_key_mints_no_method() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "M = { [\"\"] = function() return h() end }\n", &native);
    assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Method));
}

// tree-sitter.ts:4395: the signature hook signs the function.
#[test]
fn recovery_u1_lua_function_takes_the_signature_hook_output() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    native.metadata = Box::new(HookedSignature);
    let result = extract_checked("src/app.lua", "run = function() return h() end\n", &native);
    assert_eq!(node_named(&result, "run").and_then(|n| n.signature.as_deref()), Some("(hooked)"));
}

// tree-sitter.ts:4397-4398: only a receiverless function asks the export hook.
#[test]
fn recovery_u1_lua_bare_function_takes_the_export_flag_and_a_method_does_not() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    native.metadata = Box::new(AlwaysExported);
    let result = extract_checked(
        "src/app.lua",
        "run = function() return h() end\nM.run = function() return h() end\n",
        &native,
    );
    assert_eq!(node_named(&result, "run").map(|n| n.is_exported), Some(Some(true)));
    let method = result.nodes.iter().find(|n| n.kind == NodeKind::Method && n.name == "run");
    assert!(method.is_some_and(|n| n.is_exported.is_none()));
}

// tree-sitter.ts:4397, 2181-2183: a receiver composes `M::run`.
#[test]
fn recovery_u1_lua_dotted_function_is_qualified_by_its_receiver() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "M.run = function() return h() end\n", &native);
    assert_eq!(node_named(&result, "run").map(|n| n.qualified_name.as_str()), Some("M::run"));
}

// tree-sitter.ts:4419-4420: a nested table extends the receiver path.
#[test]
fn recovery_u1_lua_nested_table_function_is_qualified_by_its_extended_receiver() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked(
        "src/app.lua",
        "M = { sub = { go = function() return k() end } }\n",
        &native,
    );
    assert_eq!(node_named(&result, "go").map(|n| n.qualified_name.as_str()), Some("M.sub::go"));
}

// tree-sitter.ts:4410-4420: the extended receiver is passed down, not kept for the next field.
#[test]
fn recovery_u1_lua_nested_table_receiver_does_not_leak_to_its_sibling() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked(
        "src/app.lua",
        "M = { sub = { go = function() return k() end }, after = function() return j() end }\n",
        &native,
    );
    assert_eq!(node_named(&result, "after").map(|n| n.qualified_name.as_str()), Some("M::after"));
    assert_eq!(refs_from(&result, "after", EdgeKind::Calls), ["j"]);
}

// tree-sitter.ts:4411-4414: a comment child is not a field, and a positional field has no name.
#[test]
fn recovery_u1_lua_table_comment_child_and_positional_field_are_skipped_for_their_own_reasons() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked(
        "src/app.lua",
        "M = { -- note\n\tfunction() return h() end,\n\tsub = function() return k() end }\n",
        &native,
    );
    assert_eq!(kinds_named(&result, "sub"), [NodeKind::Method]);
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Method).count(), 1);
}

// tree-sitter.ts:4245-4246: a 100-character value takes an ellipsis.
#[test]
fn recovery_u1_lua_local_value_signature_adds_an_ellipsis_at_one_hundred_characters() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["variable_declaration"];
    native.calls = &["function_call"];
    let value = format!("'{}'", "a".repeat(98));
    let signature = format!("= {value}...");
    let result = extract_checked("src/app.lua", &format!("local s = {value}\n"), &native);
    assert_eq!(nodes_named(&result, "s"), vec![(NodeKind::Variable, Some(signature.as_str()))]);
}

// tree-sitter.ts:4261, 4290-4294: each init_declarator is a variable previewed by its own value.
#[test]
fn recovery_u1_c_multiple_declarators_each_become_a_variable_with_its_own_value() {
    let mut native = Native::new("c", Language::C);
    native.variables = &["declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked("src/app.c", "int a = 1, b = 2;\n", &native);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Variable, Some("= 1"))]);
    assert_eq!(nodes_named(&result, "b"), vec![(NodeKind::Variable, Some("= 2"))]);
}

// tree-sitter.ts:4277-4290: an array declarator is accepted and has no value.
#[test]
fn recovery_u1_c_array_declarator_is_a_variable_without_a_signature() {
    let mut native = Native::new("c", Language::C);
    native.variables = &["declaration"];
    let result = extract_checked("src/app.c", "int arr[3];\n", &native);
    assert_eq!(nodes_named(&result, "arr"), vec![(NodeKind::Variable, None)]);
}

// tree-sitter.ts:4285-4294: an init_declarator over a pointer unwraps to its name and previews its value.
#[test]
fn recovery_u1_c_pointer_initializer_takes_its_value_signature() {
    let mut native = Native::new("c", Language::C);
    native.variables = &["declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked("src/app.c", "int *p = make();\n", &native);
    assert_eq!(nodes_named(&result, "p"), vec![(NodeKind::Variable, Some("= make()"))]);
}

// tree-sitter.ts:4291-4294: a 100-character value takes an ellipsis.
#[test]
fn recovery_u1_c_initializer_of_one_hundred_characters_gets_an_ellipsis() {
    let mut native = Native::new("c", Language::C);
    native.variables = &["declaration"];
    let value = format!("\"{}\"", "a".repeat(98));
    let signature = format!("= {value}...");
    let result = extract_checked("src/app.c", &format!("char *s = {value};\n"), &native);
    assert_eq!(nodes_named(&result, "s"), vec![(NodeKind::Variable, Some(signature.as_str()))]);
}

// tree-sitter.ts:4317-4320, 4342: a C++ declaration has no direct identifier child and its initializer is not walked.
#[test]
fn guard_recovery_u1_cpp_generic_declaration_does_not_run_its_initializer() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.variables = &["declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked("src/app.cpp", "int x = make();\n", &native);
    assert!(kinds_named(&result, "x").is_empty());
    assert!(all_refs(&result, EdgeKind::Calls).is_empty());
}

// tree-sitter.ts:4303-4307: `var` makes a variable and the Swift branch sets no signature.
#[test]
fn recovery_u1_swift_var_is_a_variable_with_no_signature() {
    let mut native = Native::new("swift", Language::Swift);
    native.variables = &["property_declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked("src/app.swift", "var v = 1\n", &native);
    assert_eq!(nodes_named(&result, "v"), vec![(NodeKind::Variable, None)]);
}

// tree-sitter.ts:295-306, 4303-4305: swiftPropertyInfo takes the first simple_identifier of the name pattern, so a
// tuple pattern names its first binding only, a constant under `let`.
#[test]
fn recovery_u1_swift_tuple_pattern_names_only_its_first_binding() {
    let mut native = Native::new("swift", Language::Swift);
    native.variables = &["property_declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked("src/app.swift", "let (x, y) = pair()\n", &native);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Constant, None)]);
    assert!(kinds_named(&result, "y").is_empty());
}

// tree-sitter.ts:4315, 4328: outside an impl there is no owner qualifier.
#[test]
fn guard_recovery_u1_rust_free_const_has_no_owner_qualifier() {
    let mut native = Native::new("rust", Language::Rust);
    native.variables = &["const_item"];
    let result = extract_checked("src/app.rs", "const K: i32 = 1;\n", &native);
    assert_eq!(node_named(&result, "K").map(|n| n.qualified_name.as_str()), Some("K"));
}

// tree-sitter.ts:4315, 4328 and rust.ts:83-90: the owner is read from the impl's type text.
#[test]
fn recovery_u1_rust_impl_const_is_qualified_by_its_impl_type_when_that_type_is_not_declared() {
    let mut native = Native::new("rust", Language::Rust);
    native.variables = &["const_item"];
    let result = extract_checked("src/app.rs", "impl Foreign { const K: i32 = 1; }\n", &native);
    assert_eq!(node_named(&result, "K").map(|n| n.qualified_name.as_str()), Some("Foreign::K"));
}

// tree-sitter.ts:4164-4168, 4172: a grouped const spec with no value has one named child, so it takes no preview,
// and a `const_declaration` makes every spec a constant.
#[test]
fn recovery_u1_go_grouped_const_without_a_value_is_a_constant_with_no_signature() {
    let mut native = Native::new("go", Language::Go);
    native.variables = &["const_declaration"];
    native.calls = &["call_expression"];
    let result = extract_checked("src/app.go", "package p\n\nconst (\n\tA = 1\n\tB\n)\n", &native);
    assert_eq!(nodes_named(&result, "B"), vec![(NodeKind::Constant, None)]);
    assert_eq!(nodes_named(&result, "A"), vec![(NodeKind::Constant, Some("= 1"))]);
}

// tree-sitter.ts:4223-4227, 4230, 4245-4247: a `<const>` attribute is a named child of the local name list, so it
// takes a value index of its own; it is no assignment target, and the name after it pairs with no value.
#[test]
fn recovery_u1_lua_local_attribute_takes_a_value_index_and_the_next_name_gets_no_value() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["variable_declaration"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "local x <const>, y = 1, 2\n", &native);
    assert_eq!(nodes_named(&result, "y"), vec![(NodeKind::Variable, None)]);
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Variable, Some("= 1"))]);
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Variable).count(), 2);
}

// tree-sitter.ts:4227, 4245-4247: fewer values than names pairs by index, so the unpaired name has no signature.
#[test]
fn recovery_u1_lua_local_names_beyond_the_values_have_no_signature() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["variable_declaration"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "local a, b = 1\n", &native);
    assert_eq!(nodes_named(&result, "b"), vec![(NodeKind::Variable, None)]);
    assert_eq!(nodes_named(&result, "a"), vec![(NodeKind::Variable, Some("= 1"))]);
}

// tree-sitter.ts:4237-4238, 4370-4372, 4409-4420: a dotted target's fullName (`M.sub`) is the receiver its table's
// functions are qualified by.
#[test]
fn recovery_u1_lua_dotted_target_table_functions_take_its_dotted_full_name_as_receiver() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "M.sub = { go = function() return k() end }\n", &native);
    assert_eq!(
        node_named(&result, "go").map(|n| (n.kind, n.qualified_name.as_str())),
        Some((NodeKind::Method, "M.sub::go"))
    );
    assert_eq!(refs_from(&result, "go", EdgeKind::Calls), ["k"]);
}

// tree-sitter.ts:4380-4383: a string key's content is trimmed before it names the method.
#[test]
fn recovery_u1_lua_quoted_bracket_key_is_trimmed_before_it_names_the_method() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "M[\" run \"] = function() return h() end\n", &native);
    assert_eq!(
        node_named(&result, "run").map(|n| (n.kind, n.qualified_name.as_str())),
        Some((NodeKind::Method, "M::run"))
    );
}

// tree-sitter.ts:4395-4398: with no signature or export hook the function carries neither field.
#[test]
fn recovery_u1_lua_function_without_metadata_hooks_has_no_signature_and_no_export_flag() {
    let mut native = Native::new("lua", Language::Lua);
    native.variables = &["assignment_statement"];
    native.calls = &["function_call"];
    let result = extract_checked("src/app.lua", "run = function() return h() end\n", &native);
    assert_eq!(
        node_named(&result, "run").map(|n| (n.kind, n.signature.as_deref(), n.is_exported)),
        Some((NodeKind::Function, None, None))
    );
}

// tree-sitter.ts:4277-4287 and c-cpp.ts:13-21: an initialized function pointer's declarator is a
// function_declarator, so cDeclaratorIdentifier fails and it is skipped; the plain initializer beside it is kept.
#[test]
fn recovery_u1_c_initialized_function_pointer_is_skipped_beside_an_initialized_variable() {
    let mut native = Native::new("c", Language::C);
    native.variables = &["declaration"];
    let result = extract_checked("src/app.c", "int (*fp)(void) = 0;\nint x = 1;\n", &native);
    assert!(kinds_named(&result, "fp").is_empty());
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Variable, Some("= 1"))]);
}

// tree-sitter.ts:4277-4287 and c-cpp.ts:13-21: a pointer declarator wrapping a prototype unwraps to a
// function_declarator and is skipped; a pointer variable beside it is kept.
#[test]
fn recovery_u1_c_pointer_returning_prototype_is_skipped_beside_a_pointer_variable() {
    let mut native = Native::new("c", Language::C);
    native.variables = &["declaration"];
    let result = extract_checked("src/app.c", "int *g(void);\nint *p = 0;\n", &native);
    assert!(kinds_named(&result, "g").is_empty());
    assert_eq!(nodes_named(&result, "p"), vec![(NodeKind::Variable, Some("= 0"))]);
}

// tree-sitter.ts:4317-4327, 4342: Java's top-level local declaration takes the generic fallback, whose
// variable_declarator is named by extractName; only Rust walks the fallback's initializer, so no call is recorded.
#[test]
fn recovery_u1_java_generic_fallback_names_the_declarator_and_does_not_run_its_initializer() {
    let mut native = Native::new("java", Language::Java);
    native.variables = &["local_variable_declaration"];
    native.calls = &["method_invocation"];
    let result = extract_checked("src/App.java", "int x = make();\n", &native);
    assert!(all_refs(&result, EdgeKind::Calls).is_empty());
    assert_eq!(nodes_named(&result, "x"), vec![(NodeKind::Variable, None)]);
}

// tree-sitter.ts:4342-4349: a Rust const without a value has nothing to walk, and the next const still owns its call.
#[test]
fn guard_recovery_u1_rust_const_without_a_value_walks_nothing_and_the_next_const_owns_its_call() {
    let mut native = Native::new("rust", Language::Rust);
    native.variables = &["const_item"];
    let result = extract_checked("src/app.rs", "const K: i32;\nconst J: i32 = make();\n", &native);
    assert_eq!(kinds_named(&result, "K"), [NodeKind::Variable]);
    assert!(refs_from(&result, "K", EdgeKind::Calls).is_empty());
    assert_eq!(refs_from(&result, "J", EdgeKind::Calls), ["make"]);
}
