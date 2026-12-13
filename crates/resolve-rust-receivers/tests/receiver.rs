//! Rust calls reached through the public dispatcher.

use ::resolve_base_model::test_support::{declared, source_ref};
use ::resolve_base_model::types::ResolvedRef;
use ::shared_model::{EdgeKind, ReferenceKind};
use resolve_scope_data::RustMemo;
use resolve_rust_context::RustCx;
use resolve_rust_receivers::match_rust_call;
use resolve_language_api::Decision;

mod support;
use support::rust_project;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

fn target_of(result: Decision) -> Option<String> {
    match result {
        Decision::Answer(Some(ResolvedRef { target_node_id, .. })) => Some(target_node_id),
        _ => None,
    }
}

const SHADOW: &str = "pub struct TopKHeap;\nimpl TopKHeap {\n    pub fn new() -> Self { TopKHeap }\n}\npub struct Widget;\nimpl Widget {\n    pub fn frobnicate(&self) {}\n}\npub fn caller() {\n    let heap= TopKHeap::new();\n    let heap = spare();\n    heap.frobnicate();\n}\n";

const KNOWN_RETURN: &str = "pub struct Widget;\nimpl Widget {\n    pub fn frobnicate(&self) {}\n}\npub fn spare() -> Widget { Widget }\npub fn caller() {\n    let heap = spare();\n    heap.frobnicate();\n}\n";

#[test]
fn a_self_call_answers_the_callers_own_method() {
    let src = "pub struct Thing;\nimpl Thing {\n    pub fn get(&self) -> u8 {\n        1\n    }\n    pub fn run(&self) -> u8 {\n        self.get()\n    }\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let run = declared(&ctx, "src/lib.rs", "run");
    let get = declared(&ctx, "src/lib.rs", "get");
    let r = source_ref(src, "self.get()", "self.get", &run.id, "src/lib.rs", CALLS);
    assert_eq!(target_of(match_rust_call(&r, cx)), Some(get.id));
}

#[test]
fn an_unread_shadow_gives_its_binding_line_through_the_dispatcher() {
    let ctx = rust_project(&[("src/lib.rs", SHADOW)]);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let caller = declared(&ctx, "src/lib.rs", "caller");
    let r = source_ref(
        SHADOW,
        "heap.frobnicate()",
        "heap.frobnicate",
        &caller.id,
        "src/lib.rs",
        CALLS,
    );
    let result = match_rust_call(&r, cx);
    assert!(matches!(result, Decision::Unread(11)), "{result:?}");
}

#[test]
fn a_known_return_binding_answers_its_types_method_authoritatively() {
    let ctx = rust_project(&[("src/lib.rs", KNOWN_RETURN)]);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let caller = declared(&ctx, "src/lib.rs", "caller");
    let frobnicate = declared(&ctx, "src/lib.rs", "frobnicate");
    let r = source_ref(
        KNOWN_RETURN,
        "heap.frobnicate()",
        "heap.frobnicate",
        &caller.id,
        "src/lib.rs",
        CALLS,
    );
    let result = match_rust_call(&r, cx);
    assert_eq!(target_of(result), Some(frobnicate.id));
}

#[test]
fn an_external_type_alias_path_is_never_the_project_namesakes_function() {
    let src = "use serde_json::Value as J;\npub struct Value;\nimpl Value {\n    pub fn from(x: u8) -> Value {\n        Value\n    }\n}\nfn f() {\n    let _ = J::from(1u8);\n}\n";
    let ctx = rust_project(&[("src/lib.rs", src)]);
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let f = declared(&ctx, "src/lib.rs", "f");
    let project_from = declared(&ctx, "src/lib.rs", "from");
    let r = source_ref(src, "J::from(1u8)", "J::from", &f.id, "src/lib.rs", CALLS);
    assert_ne!(target_of(match_rust_call(&r, cx)), Some(project_from.id));
}
