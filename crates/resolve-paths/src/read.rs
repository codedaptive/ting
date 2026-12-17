use graph_data::GraphError;
use graph_api::IndexRead;
use index_data::units::{UnitIndex, Units};
use serde_json::{Map, Value};
use shared_model::EdgeKind;

/// Capture the indexed nodes and uses through read traits. Apply the host's rule 50 classifier
/// while both endpoints are available. Discard a mixed revision rather than ranking it.
pub fn read(
    graph: &dyn IndexRead,
    units: Units,
    name_only: fn(EdgeKind, Option<&Map<String, Value>>, Option<&str>, Option<&str>) -> bool,
) -> Result<UnitIndex, GraphError> {
    let revision = graph.revision()?;
    let mut out = UnitIndex {
        units,
        ..Default::default()
    };
    for file in out.units.folders.keys() {
        for n in graph.nodes_by_file(file)? {
            out.nodes.insert(n.id.clone(), n);
        }
    }
    for edge in graph.edges_of_kind(&[])? {
        if matches!(edge.kind, EdgeKind::Contains | EdgeKind::Exports) {
            continue;
        }
        let (Some(a), Some(b)) = (out.nodes.get(&edge.source), out.nodes.get(&edge.target)) else {
            continue;
        };
        let guess = name_only(
            edge.kind,
            edge.metadata.as_ref(),
            Some(&a.file_path),
            Some(&b.file_path),
        );
        out.edges.push((edge, guess));
    }
    if out.units.revision.is_some_and(|v| v != revision) || graph.revision()? != revision {
        out = UnitIndex::default();
        out.units
            .reasons
            .push(("cut-short".into(), "the index changed during the read".into()));
    }
    Ok(out)
}
