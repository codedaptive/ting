// codechi:test rit
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

use super::export_memo::ExportMemo;
use super::file_tags::FileTags;
use super::jsx_file::JsxFile;

fn at(id: &str, kind: NodeKind, language: Language, line: u32) -> Node {
    let mut n = node(id, kind, id, id, "src/a.jsx", language, line);
    n.end_line = line;
    n
}

#[test]
fn the_parents_are_the_jsx_languages_methods_functions_and_components() {
    // 4fdda779 callback-synthesizer.ts:2649, 2700-2701: the imports are read as the first parent's language.
    let (ctx, cfg, exports) = (MemoryContext::default(), ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    let nodes = [
        at("ts", NodeKind::Function, Language::Typescript, 1),
        at("method", NodeKind::Method, Language::Tsx, 2),
        at("class", NodeKind::Class, Language::Jsx, 3),
        at("func", NodeKind::Function, Language::Jsx, 4),
        at("comp", NodeKind::Component, Language::Javascript, 5),
    ];
    let text = "\n\n\n\n";
    let tags = FileTags::new(&f, &nodes, None, text).expect("a file with parents");
    assert_eq!(tags.fns.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["method", "func", "comp"]);
    assert_eq!(tags.imports_language, Language::Tsx);
    assert_eq!(tags.lines.len(), 5);
}

#[test]
fn a_file_with_no_parent_has_no_tag_reading() {
    // 4fdda779 callback-synthesizer.ts:2696-2697: `if (parents.length === 0) continue`.
    let (ctx, cfg, exports) = (MemoryContext::default(), ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.ts", &exports);
    let nodes = [at("ts", NodeKind::Function, Language::Typescript, 1)];
    assert!(FileTags::new(&f, &nodes, None, "f();").is_none());
}

#[test]
fn a_file_node_that_owns_a_line_is_a_parent() {
    // 4fdda779 callback-synthesizer.ts:2693, 2696: `createRoot(el).render(<App />)` renders from the file.
    let (ctx, cfg, exports) = (MemoryContext::default(), ProjectConfig::default(), ExportMemo::default());
    let f = JsxFile::new(&ctx, &cfg, "src/a.jsx", &exports);
    let nodes = [at("file", NodeKind::File, Language::Jsx, 1)];
    let tags = FileTags::new(&f, &nodes, None, "render(<App />);").expect("the file owns its line");
    assert!(tags.fns.is_empty());
    assert_eq!(tags.owners.file.as_ref().map(|n| n.id.as_str()), Some("file"));
    assert_eq!(tags.imports_language, Language::Jsx);
}
