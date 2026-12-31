// codechi:test zit
//! `import_source` asked from inside a native TypeScript extraction whose pre-parse rewrites the source (f2b04c92
//! tree-sitter.ts:948-957, #2474). The hook runs at the file root and returns true, so the walker adds nothing.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use ::shared::Language;
use ::tree_sitter::Node;
use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};

const WRITTEN: &str = "export type * from './x';\nexport { A } from './a';\nimport b from './b';\n";

/// Blanks `type ` to the same width, as a pre-parse that strips type-only syntax does.
struct Rewrite {
    as_written: bool,
    asked: &'static AtomicUsize,
    check: fn(&mut ExtractorContext, Node),
}

impl LanguageHooks for Rewrite {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Owned(source.replace("type ", "     "))
    }
    fn re_export_as_written(&self, _source: &str) -> bool {
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.as_written
    }
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        (self.check)(ctx, node);
        true
    }
}

fn run(as_written: bool, asked: &'static AtomicUsize, check: fn(&mut ExtractorContext, Node)) {
    let hooks = Rewrite { as_written, asked, check };
    let native = Native { calls: &[], hooks: Box::new(hooks), ..Native::bound("typescript", Language::Typescript) };
    extract_tree_sitter("src/probe.ts", WRITTEN, &native);
}

// Pinned (tree-sitter.ts:953-955): a re-export reads the source as written when the language asks, and the language
// is asked once per file.
#[test]
fn re_export_reads_the_source_as_written_when_asked() {
    static ASKED: AtomicUsize = AtomicUsize::new(0);
    run(true, &ASKED, |ctx, root| {
        let mut cursor = root.walk();
        let exports: Vec<Node> = root.named_children(&mut cursor).filter(|n| n.kind() == "export_statement").collect();
        for export in exports {
            assert_eq!(ctx.import_source(export), WRITTEN);
        }
    });
    assert_eq!(ASKED.load(Ordering::SeqCst), 1);
}

// Pinned (tree-sitter.ts:953-955): a re-export reads the pre-parsed source when the language declines.
#[test]
fn re_export_reads_the_parsed_source_when_declined() {
    static ASKED: AtomicUsize = AtomicUsize::new(0);
    run(false, &ASKED, |ctx, root| {
        let parsed = ctx.source;
        assert_ne!(parsed, WRITTEN);
        assert_eq!(ctx.import_source(find(root, "export_statement").expect("export")), parsed);
    });
}

// Pinned (tree-sitter.ts:953): any other statement reads the pre-parsed source and asks nothing.
#[test]
fn other_statement_reads_the_parsed_source_without_asking() {
    static ASKED: AtomicUsize = AtomicUsize::new(0);
    run(true, &ASKED, |ctx, root| {
        let parsed = ctx.source;
        assert_eq!(ctx.import_source(find(root, "import_statement").expect("import")), parsed);
    });
    assert_eq!(ASKED.load(Ordering::SeqCst), 0);
}
