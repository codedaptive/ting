//! MyBatis Java/Kotlin mapper method to XML statement edges (4fdda779 callback-synthesizer.ts:3458-3535).
//!
//! The XML extractor qualifies each mapper statement as `<namespace>::<id>`, the namespace being the
//! mapper interface's FQN; a JVM method's qualified name ends in `<Class>::<method>`. A statement links
//! to the one JVM method whose last two segments are `<last dotted namespace segment>::<id>`; several
//! such methods (same-named classes) give no edge, precision over recall (callback-synthesizer.ts:3514-3516).

use std::collections::{HashMap, HashSet};

use resolve_synthesis_graph::SynthesisGraph;
use ::resolve_base_model::context::ResolutionContext;
use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind, Provenance};

pub fn mybatis_java_xml_edges(graph: &dyn SynthesisGraph, _ctx: &dyn ResolutionContext) -> Vec<Edge> {
    let methods = graph.nodes_of_kind(NodeKind::Method);
    // XML side first: with no XML mapper statements, return before indexing JVM methods or walking statements (callback-synthesizer.ts:3477-3487).
    let xml_methods: Vec<&Node> = methods.iter().filter(|m| m.language == Language::Xml).collect();
    if xml_methods.is_empty() {
        return Vec::new();
    }
    let jvm_index = index_jvm_methods(&methods);
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    for xml in xml_methods {
        let Some((class_name, id)) = statement_key(&xml.qualified_name) else {
            continue;
        };
        let Some([java]) = jvm_index.get(&(class_name, id)).map(Vec::as_slice) else {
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

/// Java and Kotlin methods keyed by their last two `::` segments, both non-empty (callback-synthesizer.ts:3489-3500).
fn index_jvm_methods(methods: &[Node]) -> HashMap<(&str, &str), Vec<&Node>> {
    let mut index = HashMap::<(&str, &str), Vec<&Node>>::new();
    for method in methods.iter().filter(|m| matches!(m.language, Language::Java | Language::Kotlin)) {
        let mut parts = method.qualified_name.rsplit("::");
        let (Some(last), Some(class)) = (parts.next(), parts.next()) else {
            continue;
        };
        if last.is_empty() || class.is_empty() {
            continue;
        }
        index.entry((class, last)).or_default().push(method);
    }
    index
}

/// `<namespace>::<id>` split at the last `::` into (last dotted namespace segment, id); None when either
/// side is empty or there is no `::` (callback-synthesizer.ts:3504-3512).
fn statement_key(qualified_name: &str) -> Option<(&str, &str)> {
    let (namespace, id) = qualified_name.rsplit_once("::")?;
    if namespace.is_empty() || id.is_empty() {
        return None;
    }
    let class_name = namespace.rsplit_once('.').map_or(namespace, |(_, class)| class);
    Some((class_name, id))
}
