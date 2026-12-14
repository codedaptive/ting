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
fn imported_children_belong_to_preview_function() {
    // 4fdda779 callback-synthesizer.ts:2785-2790
    let mut f = Fixture::default();
    let content = format!("import SnippetLang from './SnippetLang';\nimport CopyButton from './CopyButton';\n{}function CodePreview() {{\n return <><SnippetLang /><CopyButton /></>;\n}}", "\n".repeat(12));
    f.file("src/CodePreview.jsx", &content, Language::Jsx);
    f.add("preview", NodeKind::Function, "CodePreview", "src/CodePreview.jsx", Language::Jsx, 15, 17);
    add_default(&mut f, "SnippetLang", "src/SnippetLang.jsx");
    add_default(&mut f, "CopyButton", "src/CopyButton.jsx");
    assert_eq!(f.edges(), vec![edge("preview", "SnippetLang", "SnippetLang", 15, false), edge("preview", "CopyButton", "CopyButton", 15, false)]);
}

#[test]
fn top_level_render_belongs_to_file() {
    // 4fdda779 callback-synthesizer.ts:2649-2664
    let mut f = Fixture::default();
    f.file("src/main.jsx", "import App from './App';\ncreateRoot(document.getElementById('root')).render(<App />);", Language::Jsx);
    add_default(&mut f, "App", "src/App.jsx");
    assert_eq!(f.edges(), vec![edge("src/main.jsx", "App", "App", 1, false)]);
}

#[test]
fn comment_and_string_tags_are_not_rendered() {
    // 4fdda779 callback-synthesizer.ts:2657-2660
    let mut f = Fixture::default();
    f.file("src/main.jsx", "function Parent() {\n // <Child/>\n const text = '<Child/>';\n}", Language::Jsx);
    f.add("parent", NodeKind::Function, "Parent", "src/main.jsx", Language::Jsx, 1, 4);
    add_default(&mut f, "Child", "src/Child.jsx");
    assert_eq!(f.edges(), vec![]);
}

#[test]
fn typescript_generic_syntax_does_not_open_a_tag() {
    // 4fdda779 callback-synthesizer.ts:2256-2260
    let mut f = Fixture::default();
    f.file("src/main.tsx", "function Parent() {\n useState<User>();\n const x = <Entry extends Base>value;\n return <div/>;\n}", Language::Tsx);
    f.add("parent", NodeKind::Function, "Parent", "src/main.tsx", Language::Tsx, 1, 5);
    add_default(&mut f, "User", "src/User.jsx");
    add_default(&mut f, "Entry", "src/Entry.jsx");
    assert_eq!(f.edges(), vec![]);
}

#[test]
fn destructured_parameter_shadows_project_namesake() {
    // 4fdda779 callback-synthesizer.ts:2759-2774
    let mut f = Fixture::default();
    f.file("src/main.jsx", "function Layout({ Footer }) {\n return <Footer/>;\n}", Language::Jsx);
    f.add("layout", NodeKind::Function, "Layout", "src/main.jsx", Language::Jsx, 1, 3);
    add_default(&mut f, "Footer", "src/Footer.jsx");
    assert_eq!(f.edges(), vec![]);
}

#[test]
fn declared_package_import_shadows_project_namesake() {
    // 4fdda779 callback-synthesizer.ts:2087-2091
    let mut f = Fixture::default();
    f.ctx.add_file("package.json", r#"{"dependencies":{"antd":"1.0.0"}}"#);
    f.file("src/main.jsx", "import { Button } from 'antd';\nfunction Parent() { return <Button/>; }", Language::Jsx);
    f.add("parent", NodeKind::Function, "Parent", "src/main.jsx", Language::Jsx, 2, 2);
    add_default(&mut f, "Button", "src/Button.jsx");
    assert_eq!(f.edges(), vec![]);
}

#[test]
fn same_file_component_wins_over_namesake() {
    // 4fdda779 callback-synthesizer.ts:2183-2188
    let mut f = Fixture::default();
    f.file("src/main.jsx", "function Parent() { return <Card/>; }\nfunction Card() {}", Language::Jsx);
    f.add("parent", NodeKind::Function, "Parent", "src/main.jsx", Language::Jsx, 1, 1);
    f.add("local", NodeKind::Function, "Card", "src/main.jsx", Language::Jsx, 2, 2);
    add_default(&mut f, "Card", "src/Card.jsx");
    assert_eq!(f.edges(), vec![edge("parent", "local", "Card", 1, false)]);
}
