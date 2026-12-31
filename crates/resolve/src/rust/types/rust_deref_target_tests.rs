// codechi:test rit
//! Sibling unit tests of `rust_deref_target`: a project type's own `impl Deref` gives its `Target` text. A bare std pointer
//! (`NonNull`) with no project `Deref` impl has no Target: only a lending `as_ref`/`as_mut` gives it a pointee, never a
//! `Deref` target.

use super::rust_deref_target::rust_deref_target;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use ::resolve_base::test_support::disk_context;

const LIB: &str = "pub struct Wrap(pub Inner);\npub struct Inner;\n\nimpl std::ops::Deref for Wrap {\n    type Target = Inner;\n    fn deref(&self) -> &Inner {\n        &self.0\n    }\n}\n";

#[test]
fn a_project_types_deref_impl_gives_its_target_text() {
    let ctx = disk_context(&[("src/lib.rs", LIB.to_string())]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let written =
        rust_deref_target("Wrap", &["src/lib.rs".to_string()], cx).expect("Wrap's Deref target");
    assert_eq!(written.text, "Inner");
    assert_eq!(written.file, "src/lib.rs");
}

/// `NonNull` has no `Deref` impl in the project, so it has no Deref target at all.
#[test]
fn a_bare_nonnull_has_no_deref_target() {
    let ctx = disk_context(&[("src/lib.rs", LIB.to_string())]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert!(rust_deref_target("NonNull", &["src/lib.rs".to_string()], cx).is_none());
}
