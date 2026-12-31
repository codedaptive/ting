// codechi:test rit
use super::is_rust_item_visible_from::is_rust_item_visible_from;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::Visibility;
use ::resolve_base::context::MemoryContext;
use crate::rust::{RustCx, RustMemo};

// fork 4fdda779 name-matcher.ts:3036-3052,10797-10800
#[test]
fn zut_r18_visibility_follows_claims_to_the_private_items_module() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"app\"\n");
    ctx.add_file("src/lib.rs", "mod scaling;");
    ctx.add_file("src/scaling.rs", "#[cfg(test)]\n#[path = \"../tests/unit/scaling_tests.rs\"]\nmod tests;");
    ctx.add_file("tests/unit/scaling_tests.rs", "#[path = \"nested.rs\"] mod nested;");
    ctx.add_file("tests/unit/nested.rs", "");
    ctx.add_file("tests/unrelated.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let mut item = node("f", NodeKind::Function, "private_fn", "private_fn", "src/scaling.rs", Language::Rust, 1);
    item.visibility = Some(Visibility::Private);
    let from = |file: &str| uref("r", "private_fn", ReferenceKind::Edge(EdgeKind::References), file, Language::Rust, 1);
    assert!(is_rust_item_visible_from(&item, &from("tests/unit/scaling_tests.rs"), cx));
    assert!(is_rust_item_visible_from(&item, &from("tests/unit/nested.rs"), cx));
    assert!(!is_rust_item_visible_from(&item, &from("tests/unrelated.rs"), cx));
}

#[test]
fn a_private_item_is_its_modules_and_those_inside_it() {
    let ctx = MemoryContext::default();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let mut alias = node("r", NodeKind::TypeAlias, "Result", "Result", "src/build/patch.rs", Language::Rust, 3);
    alias.visibility = Some(Visibility::Private);
    let from = |file: &str| uref("f", "Result", ReferenceKind::Edge(EdgeKind::References), file, Language::Rust, 1);
    assert!(is_rust_item_visible_from(&alias, &from("src/build/patch.rs"), cx));
    assert!(is_rust_item_visible_from(&alias, &from("src/build/patch/jump.rs"), cx));
    assert!(!is_rust_item_visible_from(&alias, &from("src/serve.rs"), cx));
    alias.visibility = Some(Visibility::Public);
    assert!(is_rust_item_visible_from(&alias, &from("src/serve.rs"), cx));
}
