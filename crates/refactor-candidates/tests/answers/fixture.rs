use index_data::units::{UnitIndex, Units};
use refactor_candidates::candidates;
use serde_json::{json, Value};
use shared_model::{Edge, Node};

pub(super) fn fixture(links: &[(&str, &str)]) -> (UnitIndex, Units) {
    let mut graph = UnitIndex::default();
    let mut units = Units::default();
    let mut nodes = vec![];
    let mut edges = vec![];
    for &(a, b) in links {
        for name in [a, b] {
            if units.names.contains_key(name) {
                continue;
            }
            units.names.insert(name.into(), Default::default());
            units.folders.insert(format!("{name}/f.py"), name.into());
            nodes.push(
                serde_json::from_value::<Node>(json!({
                    "id":name,"kind":"function","language":"python","name":name,"qualifiedName":name,
                    "filePath":format!("{name}/f.py"),"startLine":1,"endLine":4,
                    "startColumn":0,"endColumn":0,"updatedAt":0
                }))
                .unwrap(),
            );
        }
        edges.push(serde_json::from_value::<Edge>(json!({"source":a,"target":b,"kind":"calls","line":3})).unwrap());
    }
    graph.nodes = nodes.into_iter().map(|n| (n.id.clone(), n)).collect();
    graph.edges = edges.into_iter().map(|e| (e, false)).collect();
    (graph, units)
}

pub(super) fn rows(g: &UnitIndex, u: &Units) -> Value {
    answer(g, u, &[], true)["candidates"].clone()
}

pub(super) fn answer(g: &UnitIndex, u: &Units, selection: &[String], all: bool) -> Value {
    let mut index = g.clone();
    index.units = u.clone();
    candidates(&index, selection, all)
}
