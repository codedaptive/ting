// codechi:test rit
use super::synthesis_inputs;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::{Language, Node, NodeKind};
use ::resolve_base::test_support::node;

struct MissingFileContext {
    inner: MemoryContext,
}

impl ResolutionContext for MissingFileContext {
    fn get_all_files(&self) -> Vec<String> {
        vec!["a-missing.go".into(), "b-present.rs".into()]
    }
    fn read_file(&self, path: &str) -> Option<String> {
        self.inner.read_file(path)
    }
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.inner.get_nodes_in_file(path)
    }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_name(name)
    }
    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_qualified_name(name)
    }
    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.inner.get_node_by_id(id)
    }
    fn is_indexed_file(&self, path: &str) -> bool {
        self.get_all_files().iter().any(|file| file == path)
    }
    fn file_exists(&self, path: &str) -> bool {
        self.inner.file_exists(path)
    }
    fn is_directory(&self, path: &str) -> bool {
        self.inner.is_directory(path)
    }
    fn list_directories(&self, path: &str) -> Vec<String> {
        self.inner.list_directories(path)
    }
    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.inner.get_supertype_nodes(id)
    }
    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.inner.get_unresolved_supertype_names(id)
    }
}

#[test]
fn imported_tag_module_is_recorded_after_its_rendering_file() {
    // 4fdda779 callback-synthesizer.ts:2115-2133,5622-5638
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.jsx", "import Card from './Card';\nfunction App() { return <Card/>; }");
    ctx.add_file("src/Card.jsx", "export default function Card() {}");
    ctx.add_node(node("card-file", NodeKind::File, "Card.jsx", "Card.jsx", "src/Card.jsx", Language::Jsx, 1));
    ctx.add_node(node("card", NodeKind::Function, "Card", "Card", "src/Card.jsx", Language::Jsx, 1));
    assert_eq!(synthesis_inputs(&ctx), vec!["src/App.jsx", "src/Card.jsx"]);
}

#[test]
fn lazy_module_is_recorded_after_its_declaring_file() {
    // 4fdda779 callback-synthesizer.ts:5622-5638
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.jsx", "const Chart = lazy(() => import('./Chart'));\nfunction App() { return <Chart/>; }");
    ctx.add_file("src/Chart.jsx", "export default function Chart() {}");
    let mut binding = node("chart-binding", NodeKind::Constant, "Chart", "Chart", "src/App.jsx", Language::Jsx, 1);
    binding.start_column = 6;
    binding.end_line = 1;
    ctx.add_node(binding);
    ctx.add_node(node("chart-file", NodeKind::File, "Chart.jsx", "Chart.jsx", "src/Chart.jsx", Language::Jsx, 1));
    ctx.add_node(node("chart", NodeKind::Function, "Chart", "Chart", "src/Chart.jsx", Language::Jsx, 1));
    assert_eq!(synthesis_inputs(&ctx), vec!["src/App.jsx", "src/Chart.jsx"]);
}

#[test]
fn readable_but_unindexed_import_is_not_an_input() {
    // 4fdda779 callback-synthesizer.ts:2115-2133,5622-5638; `synthesis_inputs` drops reads the index lacks (store FK).
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.jsx", "import Card from './Card';\nimport Ghost from './Ghost';\nfunction App() { return <><Card/><Ghost/></>; }");
    ctx.add_file("src/Card.jsx", "export default function Card() {}");
    ctx.add_disk_file("src/Ghost.jsx", "export default function Ghost() {}");
    ctx.add_node(node("card-file", NodeKind::File, "Card.jsx", "Card.jsx", "src/Card.jsx", Language::Jsx, 1));
    ctx.add_node(node("card", NodeKind::Function, "Card", "Card", "src/Card.jsx", Language::Jsx, 1));
    ctx.add_node(node("ghost-file", NodeKind::File, "Ghost.jsx", "Ghost.jsx", "src/Ghost.jsx", Language::Jsx, 1));
    ctx.add_node(node("ghost", NodeKind::Function, "Ghost", "Ghost", "src/Ghost.jsx", Language::Jsx, 1));
    assert_eq!(synthesis_inputs(&ctx), vec!["src/App.jsx", "src/Card.jsx"]);
}

#[test]
fn synthesis_wiring_inputs_include_matching_indexed_files_in_context_order() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("z.go", "");
    ctx.add_file("a.rs", "impl A {}");
    ctx.add_file("b.rs", "fn main() {}");
    ctx.add_file("c.rs", "implementation");
    ctx.add_disk_file("not-indexed.go", "");

    assert_eq!(synthesis_inputs(&ctx), vec!["a.rs", "z.go"]);
}

#[test]
fn synthesis_wiring_inputs_exclude_unreadable_files_even_when_go() {
    let mut inner = MemoryContext::default();
    inner.add_file("b-present.rs", "trait T {}");
    let ctx = MissingFileContext { inner };

    assert_eq!(synthesis_inputs(&ctx), vec!["b-present.rs"]);
}
