// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

use super::export_memo::ExportMemo;
use super::file_tags::FileTags;
use super::jsx_file::JsxFile;

fn at(id: &str, kind: NodeKind, (start, end): (u32, u32)) -> Node {
    let mut n = node(id, kind, id, id, "src/a.jsx", Language::Jsx, start);
    n.end_line = end;
    n
}

fn elsewhere(name: &str) -> Node {
    node("elsewhere", NodeKind::Function, name, name, &format!("src/{name}.jsx"), Language::Jsx, 1)
}

/// What the tag `name` on `line` of `nodes[parent]` renders, given a namesake in another file.
fn scoped(text: &str, nodes: &[Node], parent: usize, (name, line): (&str, u32)) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.jsx", text);
    let (cfg, exports) = (ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    let tags = FileTags::new(&f, nodes, Some(text), text)?;
    let names = tags.span_of(&nodes[parent]);
    tags.scoped_child(&nodes[parent], &names, (name, line), elsewhere(name), &mut None).map(|n| n.id)
}

#[test]
fn a_name_the_files_own_lines_declare_is_that_local() {
    // 4fdda779 callback-synthesizer.ts:2750-2757: `const Card = vi.fn()` in a test's callback.
    let file = [at("file", NodeKind::File, (1, 2))];
    assert_eq!(scoped("const Card = vi.fn();\nrender(<Card/>);", &file, 0, ("Card", 2)), None);
    assert_eq!(scoped("x();\nrender(<Card/>);", &file, 0, ("Card", 2)), Some("elsewhere".into()));
}

#[test]
fn a_name_a_function_around_binds_is_that_local() {
    // 4fdda779 callback-synthesizer.ts:2759-2774: excalidraw renders the `Sidebar` it destructures in nested
    // functions too.
    let text = "function Page({ Sidebar }) {\n  function side() { return <Sidebar/>; }\n}";
    let nodes = [at("page", NodeKind::Function, (1, 3)), at("side", NodeKind::Function, (2, 2))];
    assert_eq!(scoped(text, &nodes, 1, ("Sidebar", 2)), None);
    let unbound = "function Page() {\n  function side() { return <Sidebar/>; }\n}";
    assert_eq!(scoped(unbound, &nodes, 1, ("Sidebar", 2)), Some("elsewhere".into()));
}

#[test]
fn a_name_the_file_destructures_at_its_top_is_every_functions_local() {
    // 4fdda779 callback-synthesizer.ts:2775-2779: refine's `const { Title } = Typography`.
    let text = "const { Title } = Typography;\nfunction Page() { return <Title/>; }";
    let nodes = [at("page", NodeKind::Function, (2, 2))];
    assert_eq!(scoped(text, &nodes, 0, ("Title", 2)), None);
}
