use ::resolve_context_memory::MemoryContext;
use shared_model::fixtures::node;
use ::shared_model::{Language, FileRecord, NodeKind};
use resolve_synthesis::synthesis_inputs;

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
    use graph_api::FileWrites;
    use graph_data::StoreBatch;
    let t = resolve_test_project::TempProject::new("missing-input", |_| graph_memory::MemoryGraph::default());
    t.write("b-present.rs", "trait T {}");
    let files = ["a-missing.go", "b-present.rs"].map(|path| FileRecord {
        path: path.into(), language: Language::Unknown, content_hash: "h".into(), size: 0,
        modified_at: 0, indexed_at: 0, node_count: 0, errors: None, generated: None,
    });
    t.store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
    let ctx = resolve_base_store::StoreContext::new(&t.store, t.root());

    assert_eq!(synthesis_inputs(&ctx), vec!["b-present.rs"]);
}
