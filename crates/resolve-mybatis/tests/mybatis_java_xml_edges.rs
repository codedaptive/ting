use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::node;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, Provenance};
use resolve_mybatis::mybatis_java_xml_edges;
use resolve_synthesis_graph::SynthesisGraph;
use std::collections::BTreeSet;

struct Graph(Vec<Node>);

fn method(id: &str, qualified_name: &str, file: &str, language: Language, line: u32) -> Node {
    node(id, NodeKind::Method, "getAccount", qualified_name, file, language, line)
}

impl SynthesisGraph for Graph {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
        self.0.iter().filter(|node| node.kind == kind).cloned().collect()
    }

    fn edges_out(&self, _id: &str, _kinds: &[EdgeKind]) -> Vec<Edge> {
        Vec::new()
    }

    fn edges_in(&self, _id: &str, _kinds: &[EdgeKind]) -> Vec<Edge> {
        Vec::new()
    }

    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.0.iter().find(|node| node.id == id).cloned()
    }

    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.0.iter().filter(|node| node.name == name).cloned().collect()
    }

    fn file_languages(&self) -> BTreeSet<Language> {
        self.0.iter().map(|node| node.language).collect()
    }
}

#[test]
fn java_mapper_links_to_xml_with_full_edge_metadata() {
    // 4fdda779 callback-synthesizer.ts:3521-3530
    let graph = Graph(vec![
        method("xml", "org.x.mapper.AccountMapper::getAccount", "mapper/AccountMapper.xml", Language::Xml, 42),
        method("java", "org.x.mapper::AccountMapper::getAccount", "src/AccountMapper.java", Language::Java, 17),
    ]);
    assert_eq!(mybatis_java_xml_edges(&graph, &MemoryContext::default()), vec![Edge {
        source: "java".into(),
        target: "xml".into(),
        kind: EdgeKind::Calls,
        line: Some(17),
        column: None,
        provenance: Some(Provenance::Heuristic),
        metadata: Some(serde_json::Map::from_iter([
            ("synthesizedBy".into(), "mybatis-java-xml".into()),
            ("via".into(), "AccountMapper.getAccount".into()),
            ("registeredAt".into(), "mapper/AccountMapper.xml:42".into()),
        ])),
    }]);
}

#[test]
fn ambiguous_mapper_classes_produce_no_edge() {
    // 4fdda779 callback-synthesizer.ts:3514-3516
    let graph = Graph(vec![
        method("xml", "org.x.mapper.AccountMapper::getAccount", "mapper/AccountMapper.xml", Language::Xml, 42),
        method("java1", "org.x::AccountMapper::getAccount", "x/AccountMapper.java", Language::Java, 17),
        method("java2", "org.y::AccountMapper::getAccount", "y/AccountMapper.java", Language::Java, 19),
    ]);
    assert_eq!(mybatis_java_xml_edges(&graph, &MemoryContext::default()), vec![]);
}

#[test]
fn malformed_xml_qualified_names_produce_no_edges() {
    // 4fdda779 callback-synthesizer.ts:3504-3509
    let graph = Graph(vec![
        method("no_separator", "AccountMapper.getAccount", "mapper/a.xml", Language::Xml, 1),
        method("no_namespace", "::getAccount", "mapper/b.xml", Language::Xml, 2),
        method("no_id", "AccountMapper::", "mapper/c.xml", Language::Xml, 3),
        method("java", "org.x::AccountMapper::getAccount", "src/AccountMapper.java", Language::Java, 17),
    ]);
    assert_eq!(mybatis_java_xml_edges(&graph, &MemoryContext::default()), vec![]);
}

#[test]
fn undotted_namespace_is_the_mapper_class() {
    // 4fdda779 callback-synthesizer.ts:3510-3512
    let graph = Graph(vec![
        method("xml", "AccountMapper::getAccount", "mapper/AccountMapper.xml", Language::Xml, 42),
        method("java", "org.x::AccountMapper::getAccount", "src/AccountMapper.java", Language::Java, 17),
    ]);
    assert_eq!(mybatis_java_xml_edges(&graph, &MemoryContext::default()), vec![Edge {
        source: "java".into(),
        target: "xml".into(),
        kind: EdgeKind::Calls,
        line: Some(17),
        column: None,
        provenance: Some(Provenance::Heuristic),
        metadata: Some(serde_json::Map::from_iter([
            ("synthesizedBy".into(), "mybatis-java-xml".into()),
            ("via".into(), "AccountMapper.getAccount".into()),
            ("registeredAt".into(), "mapper/AccountMapper.xml:42".into()),
        ])),
    }]);
}
