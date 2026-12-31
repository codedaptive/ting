use super::ColdContext;
use crate::context::ResolutionContext;
use crate::test_support::node;
use ::shared::{Language, NodeKind};
use std::path::Path;
#[test]
fn normalizes_missing_flags_and_keeps_set_flags() {
    for (flag, expected) in [
        (None, Some(false)),
        (Some(true), Some(true)),
        (Some(false), Some(false)),
    ] {
        let mut n = node(
            "id",
            NodeKind::Function,
            "run",
            "run",
            "a.rs",
            Language::Rust,
            1,
        );
        n.is_async = flag;
        n.is_exported = flag;
        n.is_static = flag;
        n.is_abstract = flag;
        let ctx = ColdContext::new(Path::new("."), &[n], &[], &[], &[]);
        let n = ctx.get_node_by_id("id").unwrap();
        assert_eq!(
            [n.is_async, n.is_exported, n.is_static, n.is_abstract],
            [expected; 4],
            "{flag:?}"
        );
    }
}
