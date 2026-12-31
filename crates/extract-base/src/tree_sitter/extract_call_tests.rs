// codechi:test rit
use super::{callable_test_support::CallableFixture, extract_tree_sitter, test_support::*};
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::ReferenceKind;

// Oracle corrected to the pin (f2b04c92 src/extraction/tree-sitter.ts:6124-6128): an identifier receiver is kept as
// `receiver.method`. The receiver-losing expectation `["send", "build"]` (blamed to 1ddeadd7) is in git history.
#[test]
fn recovery_u3_chained_member_calls_and_their_arguments_are_each_walked_once() {
    let result = run("fn f() { client.send(build()); }", &Config::default());
    assert_eq!(
        refs(&result, &named(&result, "f").id),
        ["client.send", "build"]
    );
}

// Pinned (tree-sitter.ts:6118-6121): a literal receiver calls a builtin of the literal's type, so the
// method emits nothing; no bare-name fallback may match a project symbol.
#[test]
fn recovery_u3_literal_receiver_emits_no_method_call() {
    let result = run("fn f() { \"x\".len(); }", &Config::default());
    assert_eq!(
        refs(&result, &named(&result, "f").id),
        Vec::<&str>::new()
    );
}

// Pinned (tree-sitter.ts:6131-6140): Rust `self.method()`, a `self` node receiver, keeps the `self.` prefix
// so the resolver reads the owner (#1585). The bare-name collapse applies to identifier receivers only.
#[test]
fn recovery_u3_self_receiver_keeps_the_self_prefix() {
    let result = run("fn f() { self.reset(); }", &Config::default());
    assert_eq!(
        refs(&result, &named(&result, "f").id),
        ["self.reset"]
    );
}

fn kind_refs(result: &ExtractionResult, from: &str, kind: EdgeKind) -> Vec<(String, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == from && r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

#[test]
fn a_constructor_in_a_body_instantiates_its_class_at_the_new_while_its_arguments_still_call() {
    let source = "function run() { return new Widget(make()); }";
    let plain = extract_tree_sitter("src/test.ts", source, &CallableFixture::default());
    // new_expression is always an instantiation (INSTANTIATION_KINDS, upstream f2b04c92),
    // so the default config records it too.
    assert_eq!(
        kind_refs(&plain, &named(&plain, "run").id, EdgeKind::Instantiates),
        vec![("Widget".to_string(), 1, 24)]
    );
    let result = extract_tree_sitter(
        "src/test.ts",
        source,
        &CallableFixture {
            instantiations: &["new_expression"],
            ..Default::default()
        },
    );
    let run = named(&result, "run");
    assert_eq!(
        kind_refs(&result, &run.id, EdgeKind::Instantiates),
        vec![("Widget".to_string(), 1, 24)]
    );
    assert_eq!(
        kind_refs(&result, &run.id, EdgeKind::Calls),
        vec![("make".to_string(), 1, 35)]
    );
}

#[test]
fn a_top_level_constructor_instantiates_from_its_declared_variable_or_from_the_file() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "const w = new Widget();\nnew Gadget();\n",
        &CallableFixture {
            variables: &["lexical_declaration"],
            instantiations: &["new_expression"],
            ..Default::default()
        },
    );
    let w = named(&result, "w");
    assert_eq!(
        kind_refs(&result, &w.id, EdgeKind::Instantiates),
        vec![("Widget".to_string(), 1, 10)]
    );
    let file_id = result.nodes[0].id.clone();
    assert_eq!(
        kind_refs(&result, &file_id, EdgeKind::Instantiates),
        vec![("Gadget".to_string(), 2, 0)]
    );
}

// Pinned (tsJsCalleeName 694-705, peelTsJsReceiver 666-679): a plain TS callee names an identifier or a dotted chain,
// looking through parentheses; a subscript and a sequence expression name no symbol and emit nothing.
#[test]
fn recovery_u3_ts_plain_callees_name_identifiers_and_chains_only() {
    let result = extract_tree_sitter(
        "src/test.ts",
        "function run() { handlers[type](); (a.b)(); (0, fn)(); ident(); }",
        &CallableFixture::default(),
    );
    let names: Vec<String> = kind_refs(&result, &named(&result, "run").id, EdgeKind::Calls)
        .into_iter()
        .map(|(name, _, _)| name)
        .collect();
    assert_eq!(names, ["a.b", "ident"]);
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "execution/recovery_u3_receiver_controls.rs"]
mod recovery_u3_receiver_controls;
#[cfg(test)]
#[path = "execution/recovery_u3_calls_fixture.rs"]
mod recovery_u3_calls_fixture;
#[cfg(test)]
#[path = "execution/recovery_u3_calls_receivers.rs"]
mod recovery_u3_calls_receivers;
#[cfg(test)]
#[path = "execution/recovery_u3_calls_kotlin_swift.rs"]
mod recovery_u3_calls_kotlin_swift;
#[cfg(test)]
#[path = "execution/recovery_u3_calls_cpp_stack.rs"]
mod recovery_u3_calls_cpp_stack;
#[cfg(test)]
#[path = "execution/recovery_u3_calls_instantiation.rs"]
mod recovery_u3_calls_instantiation;
#[cfg(test)]
#[path = "execution/recovery_u3_calls_static_refs.rs"]
mod recovery_u3_calls_static_refs;
#[cfg(test)]
#[path = "execution/recovery_u3_calls_java.rs"]
mod recovery_u3_calls_java;
#[cfg(test)]
#[path = "execution/recovery_u3_calls_result_chains.rs"]
mod recovery_u3_calls_result_chains;
#[cfg(test)]
#[path = "execution/recovery_u3_calls_cpp_fn_ptr.rs"]
mod recovery_u3_calls_cpp_fn_ptr;
#[cfg(test)]

#[cfg(test)]
#[path = "execution/recovery_u3_calls_body_reach.rs"]
mod recovery_u3_calls_body_reach;
#[cfg(test)]
#[path = "execution/recovery_u3_method_sweep_value_refs.rs"]
mod recovery_u3_method_sweep_value_refs;
#[cfg(test)]
#[path = "execution/recovery_u3_method_sweep_fn_refs.rs"]
mod recovery_u3_method_sweep_fn_refs;
#[cfg(test)]
#[path = "execution/recovery_u3_method_sweep_imports.rs"]
mod recovery_u3_method_sweep_imports;
#[cfg(test)]
#[path = "execution/recovery_u3_method_sweep_calls.rs"]
mod recovery_u3_method_sweep_calls;
