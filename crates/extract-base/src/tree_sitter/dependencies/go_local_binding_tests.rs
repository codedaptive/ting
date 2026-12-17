// codechi:test zit
use super::{
    go_local_binding,
    test_support::{find, with_tree},
};
use crate::tree_sitter::WalkSource;
#[test]
fn locals_but_not_own_parameters_request_scope_sensitive_deduplication() {
    for (source, expected) in [
        (
            "package p\nfunc run() { callback := other; use(callback) }",
            true,
        ),
        (
            "package p\nfunc run(callback func()) { use(callback) }",
            false,
        ),
    ] {
        with_tree("go", source, |root| {
            assert_eq!(
                go_local_binding(find(root, "function_declaration"), "callback", &WalkSource::utf8(source)),
                expected
            )
        });
    }
}
