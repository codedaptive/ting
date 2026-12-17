// codechi:test rit
use super::rust_glob_covers::rust_glob_covers;
use crate::rust::uses::RustUses;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
fn a_glob_over_the_module_or_a_super_glob_reaches_the_candidate() {
    let call = uref("f", "walk", ReferenceKind::Edge(EdgeKind::Calls), "src/walk/inner.rs", Language::Rust, 1);
    let walk = node("w", NodeKind::Function, "walk", "walk", "src/walk.rs", Language::Rust, 1);
    let mut uses = RustUses::default();
    assert!(!rust_glob_covers(&uses, &walk, &call));
    uses.globs.insert("walk".into());
    assert!(rust_glob_covers(&uses, &walk, &call));
    let mut uses = RustUses::default();
    uses.globs.insert("super".into());
    assert!(rust_glob_covers(&uses, &walk, &call));
    let far = node("x", NodeKind::Function, "walk", "walk", "other/x.rs", Language::Rust, 1);
    assert!(!rust_glob_covers(&uses, &far, &call));
}
