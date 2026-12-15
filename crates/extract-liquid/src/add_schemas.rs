//! `add_schemas`: the fork's `LiquidExtractor.extractSchema`.

use std::sync::LazyLock;

use regex::bytes::Regex;

use ::source_model::js::js_regex;
use ::source_model::js::line_number;
use super::{add_liquid_node, liquid_position, schema_name, silent_region_at, LiquidOut};
use ::shared_model::NodeKind;

/// `/\{%[-]?\s*schema\s*[-]?%\}([\s\S]*?)\{%[-]?\s*endschema\s*[-]?%\}/g`: a schema block, its body in group 1.
static SCHEMA: LazyLock<Option<Regex>> =
    LazyLock::new(|| js_regex(r"\{%[-]?\s*schema\s*[-]?%\}([\s\S]*?)\{%[-]?\s*endschema\s*[-]?%\}", ""));

/// Add a constant node for each `{% schema %}…{% endschema %}` block of `view` to `out`, contained by the file: named
/// `schema_name` of its body (id name and qualified name `schema:name`), from the block's start to the line its end
/// is on, end column 0. A block starting in a silent region (`silent_regions`) is an example, not the section's: the
/// search goes on after that region. The schema's JSON is not kept (the fork leaves it out of the docstring so no
/// setting default leaks).
pub(crate) fn add_schemas(out: &mut LiquidOut, view: &[u8], silent: &[(usize, usize)]) {
    let Some(schema) = SCHEMA.as_ref() else { return };
    let mut at = 0;
    while let Some(block) = schema.captures_at(view, at) {
        let (Some(whole), Some(body)) = (block.get(0), block.get(1)) else { break };
        if let Some((_, end)) = silent_region_at(silent, whole.start()) {
            at = end;
            continue;
        }
        at = whole.end();
        let name = schema_name(&out.units[body.range()]);
        let start = liquid_position(&out.starts, whole.start());
        let tagged = format!("schema:{name}");
        let qualified = format!("{}::{tagged}", out.file_path);
        let node = add_liquid_node(out, NodeKind::Constant, &tagged, &name, qualified, start);
        out.result.nodes[node].end_line = line_number(&out.starts, whole.end());
        out.result.nodes[node].end_column = 0;
    }
}
