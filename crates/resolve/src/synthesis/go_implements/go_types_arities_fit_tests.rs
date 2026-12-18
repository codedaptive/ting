// codechi:test zit
//! Fork 4fdda779 callback-synthesizer.ts:1334-1353 (`aritiesFit`).

use super::go_implements_fixture_tests::Go;
use super::go_types_method_arities_tests::arities;
use ::shared::NodeKind;

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_types_arities_fit() {
        let go = Go::default().ty("S", NodeKind::Struct, "pkg/s.go", 1, &[("Get", "(a int) string"), ("Put", "func()")]);
        go.with_types(|types| {
            let rows: &[(&str, &[(&str, Option<&[&str]>)], bool)] = &[
                ("one wanted arity matches", &[("Get", Some(&["2/2", "1/1"]))], true),
                ("no wanted arity matches", &[("Get", Some(&["2/2"]))], false),
                ("empty wanted set", &[("Get", Some(&[]))], false),
                ("wanted unread", &[("Get", None)], true),
                ("declared unread", &[("Put", Some(&["0/0"]))], true),
                ("not declared", &[("Other", Some(&["0/0"]))], true),
            ];
            for (case, wanted, fits) in rows {
                assert_eq!(types.arities_fit("S", &arities(wanted)), *fits, "{case}");
            }
        });
    }
}
