// codechi:test zut
use super::{cold_context_tests::reference, ColdContext};
use crate::context::ResolutionContext;
use crate::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind, UnresolvedReference};
use std::path::Path;

#[test]
fn zut_files_with_failed_imports() {
    let source = node("child", NodeKind::File, "b", "b", "b.rs", Language::Rust, 1);
    let refs = [
        (1, "crate::a::x", EdgeKind::Imports, None),
        (2, "x", EdgeKind::Imports, Some("a.rs")),
        (3, "x", EdgeKind::Calls, Some("c.rs")),
        (4, "./lib/y.ts", EdgeKind::Imports, Some("d.ts")),
        (5, "pkg.x", EdgeKind::Imports, Some("a.rs")),
    ]
    .map(|(id, name, kind, path)| UnresolvedReference {
        reference_kind: kind.into(),
        file_path: path.map(str::to_owned),
        ..reference(id, name)
    });
    let ctx = ColdContext::new(Path::new("."), &[source], &[], &[], &refs);
    for (tails, expected) in [
        (vec!["x"], vec!["a.rs", "b.rs"]),
        (vec!["y", "x", "y"], vec!["a.rs", "b.rs", "d.ts"]),
        (vec!["crate::a::x"], vec![]),
        (vec![], vec![]),
    ] {
        assert_eq!(ctx.files_with_failed_imports(&tails), expected, "{tails:?}");
    }
}
