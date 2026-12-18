// codechi:test zit
//! Fork 4fdda779 callback-synthesizer.ts:1273-1309 (`methodArities`).

use std::collections::HashSet;

use super::go_implements_fixture_tests::Go;
use super::go_types::GoArities;
use ::shared::NodeKind;

pub(super) fn arities(rows: &[(&str, Option<&[&str]>)]) -> GoArities {
    let set = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<HashSet<_>>();
    rows.iter().map(|(name, a)| (name.to_string(), a.map(set))).collect()
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_types_method_arities() {
        let go = Go::default()
            .ty("T", NodeKind::Struct, "pkg/t.go", 1, &[("Get", "(a, b int)"), ("Put", "func()")])
            .ty("S", NodeKind::Struct, "pkg/s.go", 1, &[("Get", "(a int) string"), ("Put", "()")])
            .embed("S", "T")
            .outside("S", "error", "pkg/s.go", 9);
        go.with_types(|types| {
            let want = arities(&[("Get", Some(&["1/1", "2/0"])), ("Put", None), ("Error", Some(&["0/1"]))]);
            assert_eq!(*types.method_arities("S"), want);
            assert_eq!(*types.method_arities("T"), arities(&[("Get", Some(&["2/0"])), ("Put", None)]));
        });
    }
}
