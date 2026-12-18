// codechi:test rit
use crate::driver::go::GoMemo;
use crate::rust::scope::rust_scoped_key;
use crate::rust::RustMemo;
use ::resolve_base::test_support::declared;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn typed_marks_reach_visibility_and_clearing_removes_them() {
    let caller = "fn f() { here(); }";
    let ctx = rust_project(&[
        ("src/app.rs", caller),
        (
            "src/other.rs",
            "pub struct Other;\nimpl Other {\n fn run(&self) {}\n}\n",
        ),
    ]);
    let candidate = declared(&ctx, "src/other.rs", "run");
    let r = source_ref(
        caller,
        "here()",
        "run",
        "f",
        "src/app.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    let mut memo = RustMemo::default();
    assert!(!memo.is_visible_target(&candidate, &r, &ctx, &GoMemo::default()));
    memo.typed.lock().unwrap().insert(rust_scoped_key(&r));
    assert!(memo.is_visible_target(&candidate, &r, &ctx, &GoMemo::default()));
    memo.clear();
    assert!(!memo.is_visible_target(&candidate, &r, &ctx, &GoMemo::default()));
}
