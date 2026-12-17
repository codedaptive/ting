// codechi:test rit
//! Recovery U2, context: each public ExtractorContext member a hook can read is wired to the walk. A begin_file probe
//! reads the members before any walk and records what it saw as Constant nodes, so each assertion reads the output.
//! The probe's pre_parse rewrite makes source and source-as-written differ. The dependency state has no observable
//! at begin_file and is owned by the finalization units.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named};
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::NodeExtra;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use std::borrow::Cow;

struct Probe;

impl LanguageHooks for Probe {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        Cow::Owned(source.replace("fn f", "fn g"))
    }

    fn begin_file(&self, root: Node, ctx: &mut ExtractorContext) {
        let mut names = vec![
            format!("path:{}", ctx.file_path),
            format!("parsed:{}", ctx.source),
            format!("written:{}", ctx.source_as_written),
            format!("extractor:{}", ctx.extractor.language().as_str()),
            format!("lines:{}", ctx.line_starts.len()),
        ];
        names.push(format!("nodes:{}", ctx.result.nodes.iter().map(|n| n.kind.as_str()).collect::<Vec<_>>().join(",")));
        names.push(format!("stack:{}", ctx.node_stack.join(",")));
        if ctx.hook_frames.is_empty() {
            names.push("frames-empty".to_string());
        }
        if ctx.owns_objects.get().is_none() {
            names.push("owns-unset".to_string());
        }
        for name in names {
            ctx.create_node(NodeKind::Constant, &name, root, NodeExtra::default());
        }
    }
}

fn probe_result(source: &str) -> ExtractionResult {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    native.hooks = Box::new(Probe);
    extract_checked("src/test.rs", source, &native)
}

fn has_constant(result: &ExtractionResult, name: &str) -> bool {
    kinds_named(result, name) == [NodeKind::Constant]
}

// Expected: file_path is the path the extraction was given.
#[test]
fn recovery_u2_context_file_path_is_the_path_the_extraction_was_given() {
    assert!(has_constant(&probe_result("fn f() {}"), "path:src/test.rs"));
}

// Expected: source is the pre-parsed text the walk reads, so the pre_parse rewrite is visible in it.
#[test]
fn recovery_u2_context_source_is_the_pre_parsed_text() {
    assert!(has_constant(&probe_result("fn f() {}"), "parsed:fn g() {}"));
}

// Expected: source_as_written keeps the text before pre_parse, so the rewrite does not reach it.
#[test]
fn recovery_u2_context_source_as_written_keeps_the_text_before_pre_parse() {
    assert!(has_constant(&probe_result("fn f() {}"), "written:fn f() {}"));
}

// Expected: extractor is the grammar binding of the language being walked.
#[test]
fn recovery_u2_context_extractor_is_the_language_being_walked() {
    assert!(has_constant(&probe_result("fn f() {}"), "extractor:rust"));
}

// Expected: line_starts indexes each source line, so two lines give two entries.
#[test]
fn recovery_u2_context_line_starts_index_each_source_line() {
    assert!(has_constant(&probe_result("fn f() {}\nfn h() {}"), "lines:2"));
}

// Guard, covered (tree-sitter.ts:1022-1043, 2244-2251): before the walk the context's nodes hold only the file node,
// which the pinned lifecycle pushes first, and nothing else from an earlier extraction.
#[test]
fn recovery_u2_context_result_holds_only_the_file_node_before_the_walk() {
    assert!(has_constant(&probe_result("fn f() {}"), "nodes:file"));
}

// Guard, covered (tree-sitter.ts:1040-1043, 2244-2251): before the walk the node stack holds only the file node, so a
// top-level declaration is contained by the file.
#[test]
fn recovery_u2_context_node_stack_holds_only_the_file_before_the_walk() {
    assert!(has_constant(&probe_result("fn f() {}"), "stack:file:src/test.rs"));
}

// Expected (tree-sitter.ts:2232-2243): a hook's walked set belongs to the context made for that one hook call and
// starts null, so no hook capture frame is open before the walk and no initializer root is recorded before the file
// is read.
#[test]
fn recovery_u2_context_hook_frames_start_empty() {
    assert!(has_constant(&probe_result("fn f() {}"), "frames-empty"));
}

// Expected: owns_objects starts unset; the per-file memo is filled on first use, not at begin_file.
#[test]
fn recovery_u2_context_owns_objects_starts_unset() {
    assert!(has_constant(&probe_result("fn f() {}"), "owns-unset"));
}
