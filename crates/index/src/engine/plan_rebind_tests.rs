// codechi:test rit
use std::collections::HashSet;

use super::plan_rebind::plan_rebind;
use ::shared::{Edge, EdgeKind, Language};
use ::store::ResolutionEdge;

fn edge(edge_id: i64, source: &str, file: &str, ref_name: Option<&str>) -> ResolutionEdge {
    let metadata = ref_name.map(|name| {
        let mut map = serde_json::Map::new();
        map.insert("refName".into(), name.into());
        map.insert("refKind".into(), "calls".into());
        map
    });
    ResolutionEdge {
        edge_id,
        edge: Edge {
            source: source.into(),
            target: "target-node".into(),
            kind: EdgeKind::Calls,
            metadata,
            line: Some(4),
            column: Some(8),
            provenance: None,
        },
        source_file_path: file.into(),
        source_language: Language::Rust,
    }
}

fn changed(paths: &[&str]) -> HashSet<String> {
    paths.iter().map(|path| path.to_string()).collect()
}

#[test]
fn an_edge_from_a_changed_file_is_skipped() {
    let (ids, references) = plan_rebind(vec![edge(7, "caller", "fresh.rs", Some("h.greet"))], &changed(&["fresh.rs"]));
    assert!(ids.is_empty() && references.is_empty());
}
