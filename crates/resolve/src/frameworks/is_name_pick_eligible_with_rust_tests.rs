// codechi:test zut
use super::is_name_pick_eligible_with_rust::is_name_pick_eligible_with_rust;
use crate::rust::{scope::rust_scoped_key, RustMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind, Visibility};

#[test]
fn typed_marks_do_not_extend_private_name_eligibility_to_other_files() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "run", EdgeKind::Calls.into(), "src/app.rs", Language::Rust, 3);
    let memo = RustMemo::default();
    memo.typed.lock().unwrap().insert(rust_scoped_key(&r));
    for (file, expected) in [("src/util.rs", false), ("src/app.rs", true)] {
        let mut item = node("run", NodeKind::Function, "run", "run", file, Language::Rust, 1);
        item.visibility = Some(Visibility::Private);
        assert_eq!(is_name_pick_eligible_with_rust(&item, &r, &ctx, &memo), expected, "{file}");
    }
}
