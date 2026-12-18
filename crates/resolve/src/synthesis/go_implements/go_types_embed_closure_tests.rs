// codechi:test zit
//! Fork 4fdda779 callback-synthesizer.ts:1202-1219 (`embeds`, `embedClosure`).

use super::go_implements_fixture_tests::Go;
use ::shared::NodeKind;

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_types_embed_closure() {
        let mut go = Go::default();
        for id in ["A", "B", "C", "D"] {
            go = go.ty(id, NodeKind::Struct, "pkg/a.go", 1, &[]);
        }
        let go = go.embed("A", "B").embed("A", "D").embed("B", "C").embed("C", "A");
        go.with_types(|types| {
            let rows: &[(&str, &[&str])] = &[("A", &["A", "B", "D", "C"]), ("C", &["C", "A", "B", "D"]), ("D", &["D"])];
            for (id, want) in rows {
                assert_eq!(types.embed_closure(id), *want, "{id}");
            }
            assert_eq!(types.embeds("A"), ["B", "D"]);
        });
    }
}
