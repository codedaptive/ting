use ::resolve_context_memory::MemoryContext;
use ::resolve_base_model::test_support::node;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, Provenance};
use resolve_jsx_tags::jsx_child_edges;
use resolve_synthesis_graph::SynthesisGraph;
use std::collections::BTreeSet;

#[derive(Default)]
struct Fixture {
    ctx: MemoryContext,
    nodes: Vec<Node>,
}

fn edge(source: &str, target: &str, via: &str, line: u32, wrapped: bool) -> Edge {
    let mut metadata = serde_json::Map::from_iter([
        ("synthesizedBy".into(), "jsx-render".into()),
        ("via".into(), via.into()),
    ]);
    if wrapped { metadata.insert("wrapped".into(), true.into()); }
    Edge { source: source.into(), target: target.into(), kind: EdgeKind::Calls,
        line: Some(line), column: None, provenance: Some(Provenance::Heuristic), metadata: Some(metadata) }
}

fn add_default(f: &mut Fixture, name: &str, path: &str) {
    f.file(path, &format!("export default function {name}() {{}}"), Language::Jsx);
    f.add(name, NodeKind::Function, name, path, Language::Jsx, 1, 1);
}

impl Fixture {
    fn file(&mut self, path: &str, content: &str, language: Language) {
        self.ctx.add_file(path, content);
        self.add(path, NodeKind::File, path, path, language, 1, u32::try_from(content.lines().count()).unwrap());
    }

    fn add(&mut self, id: &str, kind: NodeKind, name: &str, file: &str, language: Language, start: u32, end: u32) {
        let mut n = node(id, kind, name, name, file, language, start);
        n.end_line = end;
        if kind == NodeKind::Component { n.start_column = 6; }
        self.ctx.add_node(n.clone());
        self.nodes.push(n);
    }

    fn edges(&self) -> Vec<Edge> {
        jsx_child_edges(self, &self.ctx)
    }
}

impl SynthesisGraph for Fixture {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
        self.nodes.iter().filter(|n| n.kind == kind).cloned().collect()
    }
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> { vec![] }
    fn node_by_id(&self, id: &str) -> Option<Node> { self.nodes.iter().find(|n| n.id == id).cloned() }
    fn nodes_by_name(&self, name: &str) -> Vec<Node> { self.nodes.iter().filter(|n| n.name == name).cloned().collect() }
    fn file_languages(&self) -> BTreeSet<Language> { self.nodes.iter().map(|n| n.language).collect() }
}

#[test]
fn parent_is_capped_at_thirty_distinct_children() {
    // 4fdda779 callback-synthesizer.ts:2744-2746
    let mut f = Fixture::default();
    let tags: String = (0..31).map(|i| format!("<Child{i}/>")) .collect();
    f.file("src/main.jsx", &format!("function Parent() {{ return <>{tags}</>; }}"), Language::Jsx);
    f.add("parent", NodeKind::Function, "Parent", "src/main.jsx", Language::Jsx, 1, 1);
    for i in 0..31 {
        let name = format!("Child{i}");
        add_default(&mut f, &name, &format!("src/{name}.jsx"));
    }
    let edges = f.edges();
    assert_eq!(edges.len(), 30);
    assert!(!edges.iter().any(|e| e.target == "Child30"));
}

#[test]
fn component_wrapper_renders_wrapped_component() {
    // 4fdda779 callback-synthesizer.ts:2623-2645
    let mut f = Fixture::default();
    f.file("src/main.jsx", "const Fancy = memo(Button);\nfunction Button() {}", Language::Jsx);
    f.add("fancy", NodeKind::Component, "Fancy", "src/main.jsx", Language::Jsx, 1, 1);
    f.add("button", NodeKind::Function, "Button", "src/main.jsx", Language::Jsx, 2, 2);
    assert_eq!(f.edges(), vec![edge("fancy", "button", "Button", 1, true)]);
}

#[test]
fn a_parent_binding_a_name_renders_the_component_it_declares_inside() {
    // 4fdda779 callback-synthesizer.ts:2292-2297, 2764-2774: `const Row = …` in the table's body is that local, so
    // `<Row/>` renders the inner `Row`, not the file's top-level namesake that comes first.
    let mut f = Fixture::default();
    f.file("src/main.jsx", "function Row() { return null; }\nfunction Table() {\n const Row = () => <tr />;\n return <Row/>;\n}", Language::Jsx);
    f.add("outer", NodeKind::Function, "Row", "src/main.jsx", Language::Jsx, 1, 1);
    f.add("table", NodeKind::Function, "Table", "src/main.jsx", Language::Jsx, 2, 5);
    f.add("inner", NodeKind::Component, "Row", "src/main.jsx", Language::Jsx, 3, 3);
    assert_eq!(f.edges(), vec![edge("table", "inner", "Row", 2, false)]);
}

#[test]
fn a_name_a_function_around_the_parent_binds_renders_no_namesake() {
    // 4fdda779 callback-synthesizer.ts:2764-2774: `Page` binds `Sidebar`, so the nested `renderSide`'s `<Sidebar/>`
    // is that local; `<Card/>` still renders from both.
    let mut f = Fixture::default();
    f.file("src/main.jsx", "function Page({ Sidebar }) {\n function renderSide() {\n  return <><Sidebar/><Card/></>;\n }\n return renderSide();\n}", Language::Jsx);
    f.add("page", NodeKind::Function, "Page", "src/main.jsx", Language::Jsx, 1, 6);
    f.add("render", NodeKind::Function, "renderSide", "src/main.jsx", Language::Jsx, 2, 4);
    add_default(&mut f, "Sidebar", "src/Sidebar.jsx");
    add_default(&mut f, "Card", "src/Card.jsx");
    assert_eq!(f.edges(), vec![edge("page", "Card", "Card", 1, false), edge("render", "Card", "Card", 2, false)]);
}

#[test]
fn a_tag_in_a_top_level_value_renders_from_the_value() {
    // 4fdda779 callback-synthesizer.ts:2650-2696: `const ICONS = { a: <Icon /> }` renders from the const (#2587).
    let mut f = Fixture::default();
    f.file("src/main.jsx", "export const ICONS = { a: <Icon /> };", Language::Jsx);
    let mut icons = node("icons", NodeKind::Constant, "ICONS", "ICONS", "src/main.jsx", Language::Jsx, 1);
    (icons.end_line, icons.start_column, icons.end_column) = (1, 13, 36);
    f.ctx.add_node(icons.clone());
    f.nodes.push(icons);
    add_default(&mut f, "Icon", "src/Icon.jsx");
    assert_eq!(f.edges(), vec![edge("icons", "Icon", "Icon", 1, false)]);
}
