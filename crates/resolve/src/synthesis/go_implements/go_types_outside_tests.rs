// codechi:test zit
//! Fork 4fdda779 callback-synthesizer.ts:1221-1239 (`outside`).

use std::collections::HashMap;

use super::go_implements_fixture_tests::Go;
use super::go_types_outside::GoOutside;
use ::shared::NodeKind;

const S_GO: &str = "package pkg\nimport (\n\t\"io\"\n\t\"github.com/x/xlog\"\n)\ntype S struct {\n\tio.Writer\n\txlog.Logger\n\tother.Thing\n\tBase\n\terror\n}\n";

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_types_outside() {
        let mut go = Go::default().ty("S", NodeKind::Struct, "pkg/s.go", 6, &[]).file("pkg/s.go", S_GO);
        for (name, line) in [("Writer", 7), ("Logger", 8), ("Thing", 9), ("Base", 10), ("error", 11)] {
            go = go.outside("S", name, "pkg/s.go", line);
        }
        go.with_types(|types| {
            let methods = |m: &[(&str, &str)]| m.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<HashMap<_, _>>();
            let want = GoOutside {
                stdlib: vec![methods(&[("Write", "1/2")]), methods(&[("Error", "0/1")])],
                opaque: vec!["github.com/x/xlog.Logger".into(), "other.Thing".into(), "pkg#Base".into()],
            };
            assert_eq!(types.outside, HashMap::from([("S".to_string(), want)]));
        });
    }
}
