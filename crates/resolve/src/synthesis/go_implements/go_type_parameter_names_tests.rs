// codechi:test rit
//! Fork 4fdda779 callback-synthesizer.ts:1030-1036 (`goTypeParameterNames`).

use super::go_type_parameter_names;
use ::resolve_base::test_support::{disk_context, node};
use ::shared::{Language, NodeKind};

#[test]
fn zut_go_type_parameter_names() {
    let rows: &[(&str, &[&str])] = &[
        ("type Cache[K comparable, V any] struct {", &["K", "V"]),
        ("type Pair[K, V any] struct{}", &["K", "V"]),
        ("type Cache[K comparable,\n\tV any] struct {\n", &["K", "V"]),
        ("\tList[T interface{ ~int }] []T", &["T"]),
        ("type Plain struct {", &[]),
        ("type Open[K any,\n\n\n\tV any] struct{}", &[]),
        ("var x [2]int", &[]),
    ];
    for (source, want) in rows {
        let ctx = disk_context(&[("a.go", source.to_string())]);
        let n = node("t", NodeKind::Struct, "T", "T", "a.go", Language::Go, 1);
        assert_eq!(go_type_parameter_names(&n, &ctx), *want, "{source:?}");
    }
    let missing = node("t", NodeKind::Struct, "T", "T", "missing.go", Language::Go, 1);
    assert!(go_type_parameter_names(&missing, &disk_context(&[])).is_empty());
}
