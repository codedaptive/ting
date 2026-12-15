//! Native lifecycle for the grammar-driven walker, stopped by a cancel token. The walker parses UTF-16, as the
//! fork's web-tree-sitter does, and reads every node position through the layer built for that encoding.
//! Given a base timeout, the parse is held to the fork's per-file budget. The parser and tree release their
//! allocations on return.

use extract_base_context::Walker as _;
use crate::walker::parse_units;
use ::shared_model::ExtractionError;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::NodeKind;
use ::shared_model::Severity;
use crate::commonjs::commonjs_require_refs;
use crate::context::{CppBraceState, NativeWalker, LanguageExtractor};
use crate::control::parser_error_result;
use extract_base_context::ExtractCancel;
use crate::control::KernelError;
use crate::markup::markup_node;
use crate::pascal::flush_pascal_reads;
use crate::positions::{OffsetMap, ParseEncoding, PositionLayer};

/// Extracts `source` with the walker, or `Err(KernelError::Cancelled)` once `cancel` is set: it is checked after
/// pre-parse, by the parser's progress callback, before each node visit, and before each reference flush. Every
/// node it creates carries `updated_at`, and `value_refs` (the `CCTING_VALUE_REFS` switch) gates same-file value
/// references; the caller supplies both. `parse_timeout_ms` is the base parse timeout: given one, the parse gets the
/// fork's budget, `resolve_parse_budget_ms(base, utf16_len)` of the pre-parsed text, and a parse that runs past it
/// returns the fork's timeout answer, `parse_timeout_result` with `duration_ms` 0.0 (one `parse_error`, "Parse timed
/// out after {budget}ms", and no nodes, edges or references). With `None` the parse is unbounded. The walk reads the
/// clock only to keep that budget, and never the environment: `duration_ms` is 0.0, and a caller that wants it timed
/// calls `extract_tree_sitter_timed`. The source is parsed as UTF-16 code units, the fork's input, so node
/// offsets count two bytes per code unit and the walker reads them through `ctx.layer`.
pub fn extract_tree_sitter_with(
    path: &str,
    source: &str,
    extractor: &dyn LanguageExtractor,
    cancel: &ExtractCancel,
    updated_at: i64,
    value_refs: bool,
    parse_timeout_ms: Option<u32>,
) -> Result<ExtractionResult, KernelError> {
    let parsed = extractor.hooks().pre_parse(source, path);
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    let mut parser = ::tree_sitter::Parser::new();
    if parser.set_language(&extractor.grammar()).is_err() {
        return Ok(parser_error_result(path, extractor.language()));
    }
    let units = parsed.encode_utf16().collect::<Vec<u16>>();
    let tree = match parse_units(&mut parser, &units, path, cancel, parse_timeout_ms)? {
        Ok(tree) => tree,
        Err(answer) => return Ok(answer),
    };
    let has_error = tree.root_node().has_error();
    let cpp_brace = (extractor.language() == Language::Cpp && has_error)
        .then(|| CppBraceState::scan(&parsed))
        .flatten();
    let layer = PositionLayer::new(OffsetMap::new(&parsed, ParseEncoding::Utf16));
    let mut ctx = NativeWalker {
        state: extract_base_context::WalkState {
            file_path: path,
            source: &parsed,
            layer: &layer,
            result: ExtractionResult::default(),
            node_stack: vec![format!("file:{path}")],
            cancel,
        },
        source_as_written: source,
        extractor,
        updated_at,
        value_refs,
        ids: ::kernel::ids::NodeIdAllocator::default(),
        line_starts: ::kernel::textutil::line_starts(&parsed),
        dependencies: Default::default(),
        hook_frames: Vec::new(),
        namespace_prefix: Vec::new(),
        object_path_owners: Default::default(),
        rust_type_ids: Default::default(),
        re_exports_as_written: None,
        re_export_imports: 0,
        walk_declared_types: matches!(extractor.language(), Language::C | Language::Objc)
            || (extractor.language() == Language::Cpp && (!has_error || cpp_brace.is_some())),
        cpp_brace,
        pascal: Default::default(),
        owns_objects: Default::default(),
    };
    let mut file = markup_node(
        format!("file:{path}"),
        NodeKind::File,
        path.rsplit('/').next().unwrap_or(path),
        path.to_string(),
        path,
        extractor.language(),
        updated_at,
    );
    file.end_line = u32::try_from(parsed.split('\n').count()).unwrap_or(u32::MAX);
    file.is_exported = Some(false);
    file.docstring = extractor
        .hooks()
        .body_docstring(tree.root_node(), &ctx.walk_source())
        .filter(|doc| !doc.is_empty());
    ctx.result.nodes.push(file);
    extractor.hooks().begin_file(tree.root_node(), &mut ctx);
    ctx.extract_file_package(tree.root_node());
    ctx.visit_node(tree.root_node());
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    ctx.flush_fn_refs(tree.root_node());
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    ctx.flush_value_refs(tree.root_node());
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    flush_pascal_reads(&mut ctx);
    ctx.result
        .unresolved_references
        .extend(commonjs_require_refs(path, &parsed, extractor.language()));
    // A re-export's import of its module is not a symbol: a barrel whose other lines failed has lost them.
    let symbols = ctx.result.nodes.len() - 1 - ctx.re_export_imports;
    if has_error && symbols == 0 {
        ctx.result.errors.push(ExtractionError {
            message: format!(
                "{path}: parse produced no symbols (tree has errors) — the file is indexed but contributes nothing to the graph"
            ),
            file_path: None,
            line: None,
            column: None,
            severity: Severity::Warning,
            code: Some("parse_error".into()),
        });
    }
    if matches!(extractor.language(), Language::Rust | Language::Python) {
        extract_unit_facts::record(&mut ctx.result, tree.root_node(), |node| layer.text(node, &parsed));
    }
    Ok(ctx.state.result)
}
