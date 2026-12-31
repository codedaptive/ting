// codechi:test rit
//! Fork 4fdda779 callback-synthesizer.ts:1038-1041 (`isGoTrueAlias`).

use super::is_go_true_alias;
use ::resolve_base::test_support::{disk_context, node};
use ::shared::{Language, NodeKind};

#[test]
fn zut_is_go_true_alias() {
    let rows = [
        ("type A = B", true),
        ("type A[T any] = B[T]", true),
        ("\tA = B", true),
        ("type A B", false),
        ("type A[T any] B[T]", false),
        ("\tA B", false),
        ("var a = b", false),
    ];
    for (source, want) in rows {
        let ctx = disk_context(&[("a.go", source.to_string())]);
        let n = node("t", NodeKind::TypeAlias, "A", "A", "a.go", Language::Go, 1);
        assert_eq!(is_go_true_alias(&n, &ctx), want, "{source:?}");
    }
    let missing = node("t", NodeKind::TypeAlias, "A", "A", "missing.go", Language::Go, 1);
    assert!(!is_go_true_alias(&missing, &disk_context(&[])));
}
