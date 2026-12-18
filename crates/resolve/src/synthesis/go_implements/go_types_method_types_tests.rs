// codechi:test zit
//! Fork 4fdda779 callback-synthesizer.ts:1355-1383 (`methodTypes`).

use super::go_implements_fixture_tests::Go;
use super::go_types::GoMethodTypesByName;
use ::shared::NodeKind;

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_types_method_types() {
        let go = Go::default()
            .ty("T", NodeKind::Struct, "pkg/t.go", 1, &[("Get", "(id types.ID) error"), ("Put", "func()")])
            .ty("S", NodeKind::Struct, "pkg/s.go", 1, &[("Get", "(cb func()) bool"), ("Put", "()")])
            .embed("S", "T")
            .outside("S", "error", "pkg/s.go", 9);
        go.with_types(|types| {
            let some = |t: &str| Some(t.to_string());
            let want: GoMethodTypesByName = [
                ("Get".to_string(), Some(vec![vec![None, some("bool")], vec![some("ID"), some("error")]])),
                ("Put".to_string(), None),
                ("Error".to_string(), None),
            ]
            .into_iter()
            .collect();
            let mut got = (*types.method_types("S")).clone();
            if let Some(Some(get)) = got.get_mut("Get") {
                get.sort();
            }
            assert_eq!(got, want);
        });
    }
}
