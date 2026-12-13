//! The text an import statement is read from (f2b04c92 tree-sitter.ts:948-957).

use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;

/// A re-export reads the source as written when the language's `re_export_as_written` asks (asked once per file);
/// every other statement reads the pre-parsed source.
pub(crate) fn import_source<'a>(ctx: &mut ExtractorContext<'a>, node: Node) -> &'a str {
    if node.kind() != "export_statement" || ctx.source_as_written == ctx.source {
        return ctx.source;
    }
    let as_written = match ctx.re_exports_as_written {
        Some(as_written) => as_written,
        None => {
            let as_written = ctx.extractor.hooks().re_export_as_written(ctx.source_as_written);
            ctx.re_exports_as_written = Some(as_written);
            as_written
        }
    };
    if as_written {
        ctx.source_as_written
    } else {
        ctx.source
    }
}
