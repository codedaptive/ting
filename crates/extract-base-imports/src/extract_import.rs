//! Import nodes and references (f2b04c92 tree-sitter.ts extractImport 4768-4955). A hook that handles the statement
//! feeds the common node and reference path; one that declines leaves only the pinned multi-import cases; with no hook,
//! those cases come first and the statement itself is the fallback node.

use crate::{extract_hooked_import, extract_inline_imports, import_source};
use ::shared::NodeKind;
use ::source_files::js::js_trim_units;
use ::tree_sitter::Node;
use extract_base_context::{ExtractorContext, ImportHookOutcome, NodeExtra};
use extract_base_positions::WalkSource;

pub fn extract_import(ctx: &mut ExtractorContext, node: Node) {
    let statement_source = import_source(ctx, node);
    let units: Vec<u16> = statement_source[ctx.layer.byte_range(node)].encode_utf16().collect();
    let statement = String::from_utf16_lossy(js_trim_units(&units));
    // As-written text, sliced at parsed-text UTF-8 offsets: right where pre_parse keeps UTF-8 lengths.
    let statement_source = WalkSource {
        text: statement_source,
        layer: ctx.layer,
    };
    let outcome = ctx.extractor.hooks().extract_import(node, &statement_source, ctx);
    let absent = match outcome {
        ImportHookOutcome::Handled(info) => {
            extract_hooked_import(ctx, node, info);
            return;
        }
        ImportHookOutcome::Declined => false,
        ImportHookOutcome::Absent => true,
    };
    if extract_inline_imports(ctx, node, &statement) || !absent {
        return;
    }
    ctx.create_node(
        NodeKind::Import,
        &statement,
        node,
        NodeExtra {
            signature: Some(statement.clone()),
            ..NodeExtra::default()
        },
    );
}
