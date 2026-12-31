// codechi:test zut
use super::is_visible_target_with_rust_checked::is_visible_target_with_rust_checked;
use crate::driver::go::GoMemo;
use crate::rust::{scope::rust_scoped_key, RustMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind, Visibility};

#[test]
fn only_a_checked_typed_mark_exposes_a_private_method() {
    let ctx = MemoryContext::default();
    let mut method = node("own", NodeKind::Method, "own", "own", "src/thing.rs", Language::Rust, 2);
    method.visibility = Some(Visibility::Private);
    let r = uref("caller", "own", EdgeKind::Calls.into(), "src/app.rs", Language::Rust, 3);
    let go = GoMemo::default();
    for (marked, check_typed, expected) in [
        (true, true, true),
        (true, false, false),
        (false, true, false),
        (false, false, false),
    ] {
        let memo = RustMemo::default();
        if marked {
            memo.typed.lock().unwrap().insert(rust_scoped_key(&r));
        }
        assert_eq!(
            is_visible_target_with_rust_checked(&method, &r, &ctx, &memo, &go, check_typed),
            expected,
            "marked={marked}, check_typed={check_typed}"
        );
    }
}
