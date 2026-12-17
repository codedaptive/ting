// codechi:test rit
use super::super::{
    callable_test_support::CallableFixture, extract_tree_sitter, test_support::named,
};
use ::shared::ExtractionResult;
use ::shared::ReferenceKind;

fn fn_refs_from(result: &ExtractionResult, from: &str) -> Vec<(String, u32, u32)> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == from && r.reference_kind == ReferenceKind::FunctionRef)
        .map(|r| (r.reference_name.clone(), r.line, r.column))
        .collect()
}

// Pinned (function-ref.ts captureFnRefCandidates, mode `varinit`; TS_JS_SPEC variable_declarator `value`): a
// declared name bound to a function value captures the value, owned by the enclosing function.
#[test]
fn recovery_u3_fn_ref_variable_initializer_captures_the_value_owned_by_its_function() {
    let source = "function run() { const h = callback; }\nfunction callback() {}\n";
    let result = extract_tree_sitter("test.ts", source, &CallableFixture::default());
    assert_eq!(
        fn_refs_from(&result, &named(&result, "run").id),
        [("callback".to_string(), 1, source.find("callback").unwrap() as u32)]
    );
}

// Pinned (function-ref.ts captureFnRefCandidates, mode `rhs`): an assignment whose left side's last name equals the
// right side (`this.handler = handler`) is dropped; a different left name keeps the right side's function value.
#[test]
fn recovery_u3_fn_ref_self_named_assignment_is_dropped_and_other_targets_keep_the_value() {
    let source = "function run() { this.handler = handler; this.cb = other; }\nfunction handler() {}\nfunction other() {}\n";
    let result = extract_tree_sitter("test.ts", source, &CallableFixture::default());
    assert_eq!(
        fn_refs_from(&result, &named(&result, "run").id),
        [("other".to_string(), 1, source.find("other").unwrap() as u32)]
    );
}

// Pinned (function-ref.ts normalizeSpecial member_expression; the rhs branch of captureFnRefCandidates): a `this.`
// member on the right side is a candidate named `this.<member>`, which the gate always flushes.
#[test]
fn recovery_u3_fn_ref_this_member_on_the_right_side_is_a_candidate() {
    let source = "function run() { this.cb = this.handler; }\nfunction handler() {}\n";
    let result = extract_tree_sitter("test.ts", source, &CallableFixture::default());
    assert_eq!(
        fn_refs_from(&result, &named(&result, "run").id),
        [("this.handler".to_string(), 1, source.find("handler").unwrap() as u32)]
    );
}

// Pinned (function-ref.ts dispatch table; maybeCaptureFnRefs 1124-1135): a top-level value position is captured
// with the file as its owner, since the walk's node stack holds the file node there.
#[test]
fn recovery_u3_fn_ref_top_level_argument_is_owned_by_the_file() {
    let source = "register(callback);\nfunction callback() {}\n";
    let result = extract_tree_sitter("test.ts", source, &CallableFixture::default());
    let file_id = result.nodes[0].id.clone();
    assert_eq!(
        fn_refs_from(&result, &file_id),
        [("callback".to_string(), 1, source.find("callback").unwrap() as u32)]
    );
}

// Pinned (function-ref.ts dispatch table, TS_JS_SPEC): an expression statement is not a value position, so a bare
// function name there captures nothing.
#[test]
fn recovery_u3_fn_ref_bare_expression_statement_is_not_a_value_position() {
    let source = "function run() { callback; }\nfunction callback() {}\n";
    let result = extract_tree_sitter("test.ts", source, &CallableFixture::default());
    assert!(!result
        .unresolved_references
        .iter()
        .any(|r| r.reference_kind == ReferenceKind::FunctionRef));
}

#[test]
fn arrays_pairs_and_shorthands_capture_values_not_keys_or_callees() {
    let result = extract_tree_sitter("test.ts", "function run() { use([callback]); use({ key: callback }); use({ callback }); } function callback() {}", &CallableFixture::default());
    let refs: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::FunctionRef)
        .collect();
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].from_node_id, named(&result, "run").id);
    assert_eq!(refs[0].reference_name, "callback");
}
