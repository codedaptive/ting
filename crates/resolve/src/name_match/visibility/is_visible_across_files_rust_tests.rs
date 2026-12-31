// codechi:test rit
//! The Rust clause of `is_visible_across_files` (fork `isVisibleAcrossFiles`, its Rust branch without the typed
//! receivers' line): a private item is its module's, a trait impl's method anyone's.

use super::is_visible_across_files::is_visible_across_files;
use ::resolve_base::context::MemoryContext;
use crate::driver::go::GoMemo;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::Visibility;

fn private(kind: NodeKind, name: &str, file: &str, line: u32) -> Node {
    let mut n = node(name, kind, name, name, file, Language::Rust, line);
    n.visibility = Some(Visibility::Private);
    n
}

fn call(name: &str, file: &str) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, Language::Rust, 3)
}

#[test]
fn a_private_item_is_seen_from_its_module_only() {
    let ctx = MemoryContext::default();
    let helper = private(NodeKind::Function, "helper", "src/util.rs", 1);
    assert!(is_visible_across_files(&helper, &call("helper", "src/util/inner.rs"), &ctx, &GoMemo::default()));
    assert!(!is_visible_across_files(&helper, &call("helper", "src/caller.rs"), &ctx, &GoMemo::default()));
    let mut open = helper.clone();
    open.visibility = Some(Visibility::Public);
    assert!(is_visible_across_files(&open, &call("helper", "src/caller.rs"), &ctx, &GoMemo::default()));
}

#[test]
fn a_trait_impls_method_carries_no_pub_and_is_seen_anywhere() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("src/thing.rs", "impl Display for Thing {\n    fn fmt() {}\n}\nimpl Thing {\n    fn own() {}\n}\n");
    let fmt = private(NodeKind::Method, "fmt", "src/thing.rs", 2);
    assert!(is_visible_across_files(&fmt, &call("fmt", "src/caller.rs"), &ctx, &GoMemo::default()));
    let own = private(NodeKind::Method, "own", "src/thing.rs", 5);
    assert!(!is_visible_across_files(&own, &call("own", "src/caller.rs"), &ctx, &GoMemo::default()));
}
