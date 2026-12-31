use std::collections::HashSet;

use super::{jvm_key::jvm_key, statement_key::statement_key};

use crate::synthesis::SynthesisGraph;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Edge, EdgeKind, Language, NodeKind, Provenance};

pub fn mybatis_java_xml_edges(graph: &dyn SynthesisGraph, _ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let methods = graph.nodes_of_kind(NodeKind::Method);
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    for xml in methods.iter().filter(|m| m.language == Language::Xml) {
        let Some((class_name, id)) = statement_key(&xml.qualified_name) else {
            continue;
        };
        let mut matching = graph.nodes_by_name(id).into_iter()
            .filter(|method| jvm_key(method) == Some((class_name, id)));
        let (Some(java), None) = (matching.next(), matching.next()) else {
            continue;
        };
        if !seen.insert(format!("{}>{}", java.id, xml.id)) {
            continue;
        }
        edges.push(Edge {
            source: java.id.clone(),
            target: xml.id.clone(),
            kind: EdgeKind::Calls,
            line: Some(java.start_line),
            column: None,
            provenance: Some(Provenance::Heuristic),
            metadata: Some(serde_json::Map::from_iter([
                ("synthesizedBy".into(), "mybatis-java-xml".into()),
                ("via".into(), format!("{class_name}.{id}").into()),
                ("registeredAt".into(), format!("{}:{}", xml.file_path, xml.start_line).into()),
            ])),
        });
    }
    edges
}
