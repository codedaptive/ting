// codechi:test zit
//! Recovery U2, method sweep: the pinned call-name helpers (e338c283 tree-sitter.ts) on the decisions
//! execution/recovery_u3_receiver_controls.rs does not reach. stripRustTurbofish (574-592) with nested brackets and an
//! arrow inside the arguments, and on a call receiver (6499-6505); the Swift wrappers (546-565, 638-652) on a bare
//! and a member callee, the left edge of an inner call, and an implicit member's leading dot; isUnresolvedTsJsChain
//! (660-666) with an optional chain and with chains rooted at `this`, a call or parentheses. Every line cited below is
//! at e338c283.

use super::native_fixture::Native;
use super::observe::{extract_checked, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;

fn rust_calls(source: &str) -> Vec<String> {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    calls_of_f("src/test.rs", source, &native)
}

fn swift_calls(source: &str) -> Vec<String> {
    let mut native = Native::new("swift", Language::Swift);
    native.functions = &["function_declaration"];
    calls_of_f("src/test.swift", source, &native)
}

fn typescript_calls(source: &str) -> Vec<String> {
    let mut native = Native::new("typescript", Language::Typescript);
    native.functions = &["function_declaration"];
    calls_of_f("src/test.ts", source, &native)
}

/// The calls the function `f` records, sorted.
fn calls_of_f(path: &str, source: &str, native: &Native) -> Vec<String> {
    let result = extract_checked(path, source, native);
    refs_from(&result, "f", EdgeKind::Calls).into_iter().map(String::from).collect()
}

// Guard (tree-sitter.ts:574-592, 6720-6722): turbofish brackets nest, so `::<Vec<u8>>` is dropped whole.
#[test]
fn guard_recovery_u2_a_nested_turbofish_is_dropped_whole_from_a_path_callee() {
    assert_eq!(rust_calls("fn f() { Vec::<Vec<u8>>::new(); }"), ["Vec::new"]);
}

// Guard (tree-sitter.ts:574-592): the `>` of a `->` closes no turbofish, so a function type argument is dropped whole.
#[test]
fn guard_recovery_u2_an_arrow_inside_a_turbofish_closes_nothing() {
    assert_eq!(rust_calls("fn f() { Vec::<fn() -> u8>::new(); }"), ["Vec::new"]);
}

// Guard (tree-sitter.ts:6499-6518): a path call receiver keeps its callee without its turbofish, re-encoded as
// `Vec::new().len`, and the inner call is its own reference.
#[test]
fn guard_recovery_u2_a_turbofish_path_receiver_is_re_encoded_without_it() {
    assert_eq!(rust_calls("fn f() { Vec::<u8>::new().len(); }"), ["Vec::new", "Vec::new().len"]);
}

// Guard (tree-sitter.ts:546-565, 6270-6278): `!isReady()` parses as `(!isReady)()`; the prefix operator is peeled
// off the callee, so the call is `isReady`.
#[test]
fn guard_recovery_u2_a_swift_prefix_operator_is_peeled_off_the_callee() {
    assert_eq!(swift_calls("func f() { if !isReady() {} }"), ["isReady"]);
}

// Guard (tree-sitter.ts:546-565, 6270-6278): `!store.contains(x)` parses as `(!store.contains)(x)`; the prefix
// operator is peeled off the callee, so the call is `store.contains`.
#[test]
fn guard_recovery_u2_a_swift_prefix_operator_is_peeled_off_a_member_callee() {
    assert_eq!(swift_calls("func f() { if !store.contains(x) {} }"), ["store.contains"]);
}

// Guard (tree-sitter.ts:638-652, 6477-6492): the inner call's text is read from the innermost wrapped operand, so
// `!Foo.make().isOn()` re-encodes the type chain `Foo.make().isOn` rather than leaving the bare method.
#[test]
fn guard_recovery_u2_a_swift_inner_call_is_read_past_a_prefix_on_its_left_edge() {
    assert_eq!(swift_calls("func f() { if !Foo.make().isOn() {} }"), ["Foo.make", "Foo.make().isOn"]);
}

// Guard (tree-sitter.ts:546-549, 6748-6750): an implicit member's leading `.` is part of its name, not a wrapper, so
// `.success(x)` calls `.success`.
#[test]
fn guard_recovery_u2_a_swift_implicit_member_keeps_its_leading_dot() {
    assert_eq!(swift_calls("func f() { let r: R = .success(x) }"), [".success"]);
}

// Guard (tree-sitter.ts:660-666, 6657-6667): an identifier-rooted optional chain keeps its path, the `?.` read as `.`.
#[test]
fn guard_recovery_u2_an_optional_identifier_chain_keeps_its_dotted_path() {
    assert_eq!(typescript_calls("function f() { a?.b?.c(); }"), ["a.b.c"]);
}

// Guard (tree-sitter.ts:660-666, 786-796, 6687-6698): a chain rooted at `this` is no identifier chain, and a `this`
// chain keeps the bare method name.
#[test]
fn guard_recovery_u2_a_deep_this_chain_keeps_the_bare_method() {
    assert_eq!(typescript_calls("function f() { this.a.b.c(); }"), ["c"]);
}

// Guard (tree-sitter.ts:660-666, 6687-6698): a chain rooted at a call or at parentheses is no identifier chain and no
// bare receiver, so it names nothing; only the inner call `f2` is recorded.
#[test]
fn guard_recovery_u2_call_and_parenthesis_rooted_chains_name_nothing() {
    assert_eq!(typescript_calls("function f() { f2().list.map(); (a).b.c(); }"), ["f2"]);
}
