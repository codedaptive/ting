// codechi:test rit
//! A Swift member call resolved through its receiver, strategy by strategy.

use crate::name_match::ExactNameMemo;
use super::match_method_call::match_method_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::import_resolver::JsImportResolver;
use crate::test_support::swift_project;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::NodeKind;
use ::shared::EdgeKind;
use ::shared::Language;

mod integration {
    use super::*;

    const DEFS: &str = "final class Store {
        func contains(_ id: Int) -> Bool { false }
    }
    final class Bag {
        func contains(_ id: Int) -> Bool { true }
        func shake() {}
    }
    ";

    const USE: &str = "final class Screen {
        func a(_ b: Bag) -> Bool { b.contains(1) }
        func b() -> Bool { Store.contains(1) }
        func c() -> Bool { store.contains(1) }
        func d() -> Int { JSONDecoder.decode(1) }
        func e() -> Bool { thing.shake() }
        func f(_ s: Store) { s.shake() }
    }
    ";

    fn reached(name: &str, line: u32) -> Option<(String, f64)> {
        let ctx: MemoryContext = swift_project(&[
            ("Sources/App/Defs.swift", DEFS),
            ("Sources/App/Use.swift", USE),
        ]);
        let r = uref(
            "c",
            name,
            EdgeKind::Calls.into(),
            "Sources/App/Use.swift",
            Language::Swift,
            line,
        );
        let m = match_method_call(&r, &ctx, &ExactNameMemo::default(), &SwiftMemo::default(), None, &JsImportResolver::new())?;
        Some((
            ctx.get_node_by_id(&m.target_node_id)?.qualified_name,
            m.confidence,
        ))
    }

    // Fork name-matcher.ts:25211-25225.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_a_typed_receiver_then_a_class_then_a_capitalized_receiver() {
        assert_eq!(
            reached("b.contains", 2),
            Some(("Bag::contains".into(), 0.9))
        );
        assert_eq!(
            reached("Store.contains", 3),
            Some(("Store::contains".into(), 0.85))
        );
        assert_eq!(
            reached("store.contains", 4),
            Some(("Store::contains".into(), 0.8))
        );
    }

    // Fork name-matcher.ts:25211-25225.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_an_outside_type_receiver_stops_and_a_lone_method_is_guessed() {
        assert_eq!(reached("JSONDecoder.decode", 5), None);
        assert_eq!(reached("thing.shake", 6), Some(("Bag::shake".into(), 0.7)));
    }

    /// Fork wrong: `s: Store` types the receiver, Store has no `shake`, and the fork goes on to guess by name
    /// (only an undeclared type stops it), so `s.shake()` reaches `Bag::shake`. This port matches the fork.
    // Fork name-matcher.ts:25211-25225.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_fork_a_typed_receiver_whose_type_lacks_the_method_falls_to_the_guesses() {
        assert_eq!(reached("s.shake", 7), Some(("Bag::shake".into(), 0.7)));
    }

    // Fork name-matcher.ts:25211-25225.
    #[test]
    #[ignore = "fork wrong: a receiver typed as a project type that lacks the method is that type's call, never another type's method by name"]
    fn zit_correct_a_typed_receiver_whose_type_lacks_the_method_reaches_nothing() {
        assert_eq!(reached("s.shake", 7), None);
    }

    fn shard_target(language: Language, name: &str) -> Option<String> {
        let file = "src/test";
        let ctx = context_of(vec![
            node("shard", NodeKind::Struct, "Shard", "Shard", file, language, 1),
            node("remove", NodeKind::Method, "remove_file", "Shard::remove_file", file, language, 2),
        ]);
        let r = uref("caller", name, EdgeKind::Calls.into(), file, language, 4);
        match_method_call(&r, &ctx, &ExactNameMemo::default(), &SwiftMemo::default(), None, &JsImportResolver::new()).map(|m| m.target_node_id)
    }

    // Fork name-matcher.ts:25221-25225 refuses a lowercase Rust module path before name guessing.
    #[test]
    fn zit_rust_lowercase_module_path_is_not_a_method() {
        assert_eq!(shard_target(Language::Rust, "fs::remove_file"), None);
    }

    // Fork name-matcher.ts:25221-25225 also refuses an underscore-prefixed Rust module path.
    #[test]
    fn zit_rust_underscore_module_path_is_not_a_method() {
        assert_eq!(shard_target(Language::Rust, "_x::remove_file"), None);
    }

    // Fork name-matcher.ts:25221-25225 retains a Rust type-qualified method.
    #[test]
    fn zit_rust_type_path_keeps_its_method() {
        assert_eq!(shard_target(Language::Rust, "Shard::remove_file").as_deref(), Some("remove"));
    }

    // Fork name-matcher.ts:25221-25225 limits the module-path refusal to Rust.
    #[test]
    fn zit_non_rust_lowercase_path_can_guess_the_method() {
        assert_eq!(shard_target(Language::Swift, "fs::remove_file").as_deref(), Some("remove"));
    }

    // This port takes `receiver.method` names (Objective-C selector keywords included) and `Class::method` names
    // (`split_method_ref`); it does not take the fork's JS `$` names, C++ operator names or Ruby `!` and `?` names
    // (name-matcher.ts:24374-24400).
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_a_name_that_is_no_member_call() {
        assert_eq!(reached("contains", 2), None);
        assert_eq!(reached("Store().contains", 3), None);
    }

    fn external_receiver_target(language: Language, kind: NodeKind, receiver: &str, owner: &str, method: &str) -> Option<String> {
        let file = "src/example.rs";
        let ctx = context_of(vec![
            node("receiver", kind, receiver, receiver, file, language, 1),
            node("owner", NodeKind::Struct, owner, owner, file, language, 3),
            node("method", NodeKind::Method, method, &format!("{owner}::{method}"), file, language, 4),
        ]);
        let r = uref("caller", &format!("{receiver}::{method}"), EdgeKind::Calls.into(), file, language, 20);
        match_method_call(&r, &ctx, &ExactNameMemo::default(), &SwiftMemo::default(), None, &JsImportResolver::new()).map(|m| m.target_node_id)
    }

    // Fork name-matcher.ts:25211-25220, 15367-15370.
    #[test]
    fn zit_match_method_call_rust_enum_member_does_not_open_uuid() {
        assert_eq!(external_receiver_target(Language::Rust, NodeKind::EnumMember, "Uuid", "BridgeConfig", "parse_str"), None);
    }

    // Fork name-matcher.ts:25211-25220, 15367-15370.
    #[test]
    fn zit_match_method_call_rust_function_does_not_open_client() {
        assert_eq!(external_receiver_target(Language::Rust, NodeKind::Function, "Client", "McpStdioClient", "connect"), None);
    }

    // Fork name-matcher.ts:25211-25220, 15367-15370.
    #[test]
    fn zit_match_method_call_rust_enum_and_trait_keep_uuid_open() {
        for kind in [NodeKind::Enum, NodeKind::Trait] {
            assert_eq!(external_receiver_target(Language::Rust, kind, "Uuid", "BridgeConfig", "parse_str").as_deref(), Some("method"), "{kind:?}");
        }
    }

    // Fork name-matcher.ts:25211-25220.
    #[test]
    fn zit_match_method_call_swift_enum_member_keeps_uuid_open() {
        assert_eq!(external_receiver_target(Language::Swift, NodeKind::EnumMember, "Uuid", "BridgeConfig", "parse_str").as_deref(), Some("method"));
    }

    // Fork name-matcher.ts:25211-25220, 15367-15370.
    #[test]
    fn zit_match_method_call_csharp_enum_member_does_not_open_uuid() {
        assert_eq!(external_receiver_target(Language::Csharp, NodeKind::EnumMember, "Uuid", "BridgeConfig", "parse_str"), None);
    }

    // Fork name-matcher.ts:25211-25220; later name and fuzzy fallbacks must not recreate the edge.
    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_match_method_call_rust_external_uuid_does_not_fall_through_to_bridge_config() {
        let file = "src/lib.rs";
        let ctx = crate::test_support::rust_project(&[(file, r#"use uuid::Uuid;
enum IdKind { Uuid, Seq }
struct BridgeConfig;
impl BridgeConfig { pub fn parse_str(s: &str) -> Self { BridgeConfig } }
fn load() { let _ = Uuid::parse_str("x"); }
"#)]);
        let caller = ctx.get_nodes_by_name("load").into_iter().next().unwrap();
        let target = ctx.get_nodes_by_name("parse_str").into_iter().next().unwrap();
        let r = uref(&caller.id, "Uuid::parse_str", EdgeKind::Calls.into(), file, Language::Rust, 5);
        let result = crate::name_match::match_reference(&r, &ctx, &SwiftMemo::default(), &crate::rust::RustMemo::default(), &crate::name_match::ExactNameMemo::default(), &crate::driver::go::GoMemo::default(), &JsImportResolver::new());
        assert_ne!(result.map(|m| m.target_node_id), Some(target.id));
    }
}
