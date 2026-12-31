// codechi:test zut
use std::collections::BTreeSet;

use super::super::move_below::SourcedEdge;
use super::reference_names::reference_names;
use ::shared::{Edge, EdgeKind, Language};

fn sourced(name: Option<&str>) -> SourcedEdge {
    SourcedEdge {
        file: "a.rs".into(),
        language: Language::Rust,
        edge: Edge {
            source: "s".into(),
            target: "t".into(),
            kind: EdgeKind::Calls,
            line: Some(1),
            column: Some(0),
            metadata: name.map(|name| [("refName".to_string(), name.into())].into_iter().collect()),
            provenance: None,
        },
    }
}

#[test]
fn names_come_from_the_reference_stamp_and_unstamped_edges_give_none() {
    let edges = [sourced(Some("run")), sourced(None), sourced(Some("helper")), sourced(Some("run"))];
    let expected: BTreeSet<String> = ["helper", "run"].into_iter().map(str::to_string).collect();
    assert_eq!(reference_names(&edges), expected);
}
