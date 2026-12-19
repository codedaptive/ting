// codechi:test zut
use super::is_visible_across_files_with_rust::is_visible_across_files_with_rust;
use crate::driver::go::GoMemo;
use crate::rust::{scope::rust_scoped_key, RustMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind, Visibility};

#[test]
fn cross_file_visibility_ignores_typed_marks() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "run", EdgeKind::Calls.into(), "src/app.rs", Language::Rust, 3);
    let memo = RustMemo::default();
    memo.typed.lock().unwrap().insert(rust_scoped_key(&r));
    let go = GoMemo::default();
    for (visibility, expected) in [(Visibility::Private, false), (Visibility::Public, true)] {
        let mut item = node("run", NodeKind::Function, "run", "run", "src/util.rs", Language::Rust, 1);
        item.visibility = Some(visibility);
        assert_eq!(
            is_visible_across_files_with_rust(&item, &r, &ctx, &memo, &go),
            expected,
            "{visibility:?}"
        );
    }
}
