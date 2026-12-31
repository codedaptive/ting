// codechi:test rit
//! Recovery U2, lifecycle: the pinned file docstring is attached only when truthy; a re-export's import node is not a
//! symbol for the parse-warning count; the re-export as-written verdict is asked only for a changed source and at most
//! once per file; a CommonJS require is a file imports reference after the walk. Guards are on covered behaviour.

use super::native_fixture::Native;
use super::observe::extract_checked;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::ImportHookOutcome;
use crate::tree_sitter::ImportInfo;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::Severity;
use ::tree_sitter::Node;
use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;
use crate::tree_sitter::WalkSource;

struct FileDoc(&'static str);
impl LanguageHooks for FileDoc {
    fn body_docstring(&self, node: Node, _source: &WalkSource<'_>) -> Option<String> {
        (node.kind() == "source_file").then(|| self.0.to_string())
    }
}

fn file_docstring(doc: &'static str) -> Option<String> {
    let mut native = Native::new("rust", Language::Rust);
    native.functions = &["function_item"];
    native.hooks = Box::new(FileDoc(doc));
    let result = extract_checked("src/test.rs", "fn f() {}", &native);
    result.nodes.first().and_then(|file| file.docstring.clone())
}

// Expected (tree-sitter.ts:1037-1038): the pinned lifecycle attaches the file docstring only when it is truthy.
#[test]
fn recovery_u2_an_empty_file_docstring_is_not_attached() {
    assert_eq!(file_docstring(""), None);
}

// Guard, covered: a non-empty file docstring is the file node's docstring.
#[test]
fn recovery_u2_a_non_empty_file_docstring_is_attached_to_the_file_node() {
    assert_eq!(file_docstring("File prose").as_deref(), Some("File prose"));
}

/// Whether a TypeScript source mapped with `import_statement` imports warns, and how many import nodes it mints.
fn parse_warning_and_imports(source: &str) -> (bool, usize) {
    let mut native = Native::new("typescript", Language::Typescript);
    native.imports = &["import_statement"];
    let result = extract_tree_sitter("src/test.ts", source, &native);
    let warns = result.errors.iter().any(|error| matches!(error.severity, Severity::Warning));
    (warns, result.nodes.iter().filter(|n| n.kind == NodeKind::Import).count())
}

// Expected (tree-sitter.ts:1959-1971, 1068-1078): a TS re-export (`export ... from`) takes the re-export branch, which
// mints its import node and counts it in reExportImports; the symbol count subtracts it, so a re-export alone on a
// broken tree warns while its import node is kept.
#[test]
fn recovery_u2_a_re_export_import_is_not_a_symbol_for_the_parse_warning() {
    assert_eq!(parse_warning_and_imports("export * from './a';\n((("), (true, 1));
}

// Guard, covered (tree-sitter.ts:1946-1948, 4951-4954, 1068-1078): a plain import goes through the import types and
// is a symbol, so the same broken tree gives no warning.
#[test]
fn recovery_u2_a_plain_import_is_a_symbol_and_suppresses_the_parse_warning() {
    assert_eq!(parse_warning_and_imports("import './a';\n((("), (false, 1));
}

struct ReExports {
    as_written: bool,
    changed: bool,
    verdicts: Rc<Cell<usize>>,
}

impl LanguageHooks for ReExports {
    fn pre_parse<'a>(&self, source: &'a str, _path: &str) -> Cow<'a, str> {
        if self.changed {
            Cow::Owned(source.replace("'./a'", "'./b'"))
        } else {
            Cow::Borrowed(source)
        }
    }
    fn re_export_as_written(&self, _source: &str) -> bool {
        self.verdicts.set(self.verdicts.get() + 1);
        self.as_written
    }
    fn extract_import(
        &self,
        _node: Node,
        statement_source: &WalkSource<'_>,
        _ctx: &mut ExtractorContext,
    ) -> ImportHookOutcome {
        ImportHookOutcome::Handled(ImportInfo {
            module_name: "module".into(),
            signature: statement_source.to_string(),
            handled_refs: true,
        })
    }
}

/// The number of verdict calls, and the first import node's signature, for a TypeScript source.
fn re_exports(source: &str, as_written: bool, changed: bool) -> (usize, Option<String>) {
    let verdicts = Rc::new(Cell::new(0_usize));
    let mut native = Native::new("typescript", Language::Typescript);
    native.imports = &["export_statement"];
    native.hooks = Box::new(ReExports {
        as_written,
        changed,
        verdicts: Rc::clone(&verdicts),
    });
    let result: ExtractionResult = extract_checked("src/test.ts", source, &native);
    let signature = result
        .nodes
        .iter()
        .find(|n| n.kind == NodeKind::Import)
        .and_then(|n| n.signature.clone());
    (verdicts.get(), signature)
}

// Expected (tree-sitter.ts:953-957, 1012-1016): the pinned importSource returns the parsed source before asking the
// verdict unless the source changed
// (sourceAsWritten is set only then).
#[test]
fn recovery_u2_an_unchanged_source_never_asks_the_re_export_verdict() {
    let (verdicts, _) = re_exports("export * from './a';\nexport * from './b';\n", false, false);
    assert_eq!(verdicts, 0);
}

// Expected (tree-sitter.ts:955): a changed source asks the verdict once and memoizes it for every re-export.
#[test]
fn recovery_u2_a_changed_source_asks_the_re_export_verdict_once_per_file() {
    let (verdicts, _) = re_exports("export * from './a';\nexport * from './a';\n", false, true);
    assert_eq!(verdicts, 1);
}

// Guard, covered: with the verdict true, a changed re-export reads its statement as written, before preparse.
#[test]
fn recovery_u2_a_changed_re_export_keeps_its_statement_as_written_when_asked() {
    let (_, signature) = re_exports("export * from './a';", true, true);
    assert_eq!(signature.as_deref(), Some("export * from './a';"));
}

// Guard, covered: with the verdict false, a changed re-export reads the parsed statement.
#[test]
fn recovery_u2_a_changed_re_export_reads_the_parsed_statement_when_not_asked() {
    let (_, signature) = re_exports("export * from './a';", false, true);
    assert_eq!(signature.as_deref(), Some("export * from './b';"));
}

// Expected (tree-sitter.ts:1063-1066, commonjs-requires.ts:44-71): the pinned lifecycle appends the CommonJS require
// as a file imports reference after the walk, from the
// file node (`commonJsRequireRefs` after the flushes).
#[test]
fn recovery_u2_a_commonjs_require_is_a_file_imports_reference_after_the_walk() {
    let native = Native::new("javascript", Language::Javascript);
    let result = extract_tree_sitter(
        "src/app.js",
        "const app = require('./application');\n",
        &native,
    );
    assert!(result.unresolved_references.iter().any(|r| {
        r.from_node_id == "file:src/app.js"
            && r.reference_name == "./application"
            && r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports)
    }));
}
