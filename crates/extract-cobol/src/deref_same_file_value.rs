//! cobol.ts:117-135 `derefSameFileValue`: a CICS option's data name read back to the literal its item holds.

use super::js_view_of;
use ::extract_base::tree_sitter::ExtractorContext;
use ::regex::bytes::Regex;
use ::shared::NodeKind;
use ::source_files::js::js_regex;
use std::sync::LazyLock;

/// The VALUE literal in a data item's signature (`PIC X(04) VALUE 'CB00'`).
static VALUE_LITERAL: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r#"(?i)\bVALUE\s+['"]([A-Za-z0-9$#@-]+)['"]"#, ""));

/// The quoted VALUE of the first data item (variable, field or constant) of this file named `name`, compared
/// case-insensitively, among the nodes extracted so far: the DATA DIVISION precedes the PROCEDURE DIVISION, so its
/// items are already there. None when that first item has no quoted VALUE, or no item has the name.
pub(crate) fn deref_same_file_value(name: &str, ctx: &ExtractorContext) -> Option<String> {
    let upper = name.to_uppercase();
    let item = ctx.result.nodes.iter().find(|node| {
        node.file_path == ctx.file_path
            && matches!(node.kind, NodeKind::Variable | NodeKind::Field | NodeKind::Constant)
            && node.name.to_uppercase() == upper
    })?;
    let view = js_view_of(item.signature.as_deref()?);
    let literal = VALUE_LITERAL.as_ref()?.captures(&view)?.get(1)?;
    Some(String::from_utf8_lossy(literal.as_bytes()).into_owned())
}
