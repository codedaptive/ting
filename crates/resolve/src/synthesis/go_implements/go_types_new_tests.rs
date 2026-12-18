// codechi:test zut
//! Fork 4fdda779 callback-synthesizer.ts:1137-1202 (the Go types, their kinds and embeddings).

use std::collections::HashMap;

use super::go_implements_fixture_tests::Go;
use ::shared::{Language, NodeKind};

mod integration {
    use super::*;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn zit_go_types_new() {
        let mut go = Go::default()
            .ty("B", NodeKind::TypeAlias, "a.go", 5, &[])
            .ty("A", NodeKind::Struct, "a.go", 5, &[])
            .ty("C", NodeKind::Struct, "0.go", 9, &[])
            .ty("I", NodeKind::Interface, "a.go", 1, &[])
            .ty("J", NodeKind::Struct, "j.go", 1, &[])
            .embed("A", "B")
            .embed("A", "X")
            .embed("I", "A");
        go.nodes.last_mut().unwrap().language = Language::Java;
        go.with_types(|types| {
            let ids = |nodes: &[::shared::Node]| nodes.iter().map(|n| n.id.clone()).collect::<Vec<_>>();
            assert_eq!(ids(&types.implementers), ["C", "A", "B"]);
            assert_eq!(ids(&types.interfaces), ["I"]);
            assert_eq!(types.embeds, HashMap::from([("A".to_string(), vec!["B".to_string()])]));
        });
    }
}
