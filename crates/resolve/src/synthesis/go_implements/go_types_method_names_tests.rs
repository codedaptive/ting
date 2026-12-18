// codechi:test zit
//! Fork 4fdda779 callback-synthesizer.ts:1242-1257 (`methodNames`).

use std::collections::HashSet;

use super::go_implements_fixture_tests::Go;
use super::go_method_names::GoMethodNames;
use ::shared::NodeKind;

fn set(items: &[&str]) -> HashSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_types_method_names() {
        let go = Go::default()
            .ty("Base", NodeKind::Struct, "pkg/base.go", 1, &[("Get", "()")])
            .ty("Outer", NodeKind::Struct, "pkg/outer.go", 1, &[("Put", "()")])
            .embed("Outer", "Base")
            .outside("Outer", "Thing", "pkg/outer.go", 5)
            .outside("Outer", "error", "pkg/outer.go", 6);
        go.with_types(|types| {
            let rows = [
                ("Base", GoMethodNames { methods: set(&["Get"]), opaque: set(&[]), composite: false }),
                ("Outer", GoMethodNames { methods: set(&["Put", "Get", "Error"]), opaque: set(&["pkg#Thing"]), composite: true }),
            ];
            for (id, want) in rows {
                assert_eq!(types.method_names(id), want, "{id}");
            }
        });
    }
}
