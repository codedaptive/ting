// codechi:test rit
use super::rust_path_item::rust_path_item;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use crate::test_support::RustCaller;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

fn fixture() -> RustCaller {
    RustCaller {
        ctx: rust_project(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "pub mod core; pub mod content; pub mod storage; pub mod audit; pub mod deep; pub mod util;\n"),
            ("src/util.rs", "pub fn take() {}\n"),
            ("src/core/mod.rs", "pub mod service;\n"),
            ("src/core/service.rs", "pub fn register() {}\n"),
            ("src/content.rs", "pub struct Store;\nimpl Store { pub fn put() {} }\n"),
            ("src/storage.rs", "pub struct Storage;\nimpl Storage { pub fn row_store() {} }\n"),
            ("src/audit.rs", "pub enum Value { Bitmap(u32) }\n"),
            ("src/deep/mod.rs", "pub mod inner;\n"),
            ("src/deep/inner.rs", "use crate::storage::Storage;\nfn run() {}\n"),
        ]),
    }
}

fn at_inner() -> UnresolvedRef {
    uref("run", "x", ReferenceKind::Edge(EdgeKind::Calls), "src/deep/inner.rs", Language::Rust, 2)
}

fn answer(path: &str, typed: bool, variants: bool) -> Option<(String, String, u32)> {
    let p = fixture();
    let memo = RustMemo::default();
    let segs: Vec<String> = path.split("::").map(String::from).collect();
    rust_path_item(&segs, typed, variants, 0, &at_inner(), RustCx { ctx: &p.ctx, memo: &memo })
        .map(|n| (n.file_path, n.name, n.start_line))
}

// name-matcher.ts:11253-11255 — an untyped path names the module's own item.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_untyped_path_names_the_modules_function() {
    assert_eq!(
        answer("crate::core::service::register", false, false),
        Some(("src/core/service.rs".into(), "register".into(), 1)),
    );
}

// name-matcher.ts:11248-11254 — a typed path names its type's member; untyped, a method is no path item.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_typed_path_names_the_types_member_and_an_untyped_one_does_not() {
    assert_eq!(
        answer("crate::content::Store::put", true, false),
        Some(("src/content.rs".into(), "put".into(), 2)),
    );
    assert_eq!(answer("crate::content::Store::put", false, false), None);
}

// name-matcher.ts:11232-11236 — a typed path whose type is one segment reads it through the `use` binding it.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_one_segment_type_is_the_one_a_use_binds() {
    assert_eq!(
        answer("Storage::row_store", true, false),
        Some(("src/storage.rs".into(), "row_store".into(), 2)),
    );
}

// name-matcher.ts:11254 — an enum variant is an item only for a `use`'s path.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_variant_is_named_only_with_variants() {
    assert_eq!(answer("crate::audit::Value::Bitmap", false, true), Some(("src/audit.rs".into(), "Bitmap".into(), 1)));
    assert_eq!(answer("crate::audit::Value::Bitmap", false, false), None);
}

// name-matcher.ts:11237-11245 — a bare head missing below the module is read from the crate root, `self::` never.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_bare_head_falls_back_to_the_crate_root_and_self_does_not() {
    assert_eq!(answer("util::take", false, false), Some(("src/util.rs".into(), "take".into(), 1)));
    assert_eq!(answer("self::util::take", false, false), None);
}
