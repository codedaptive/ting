//! `add_shopify_sections`: the fork's `LiquidExtractor.extractShopifyJsonSections`.

use std::collections::HashSet;

use ::extract_base::markup::bare_ref;
use ::source_files::liquid::json::parse_json;
use ::source_files::liquid::json::JsonKind;
use ::source_files::liquid::json::JsonValue;
use super::{liquid_position, LiquidOut};
use ::shared::EdgeKind;

/// Add a `references` reference from the file to `sections/<type>.liquid` for each section a Shopify OS 2.0 JSON
/// template or section group lists: the root object's `sections` object maps an id to `{ "type": … }`, and each
/// string `type` not seen before in the file names a section, referenced where its value's opening quote is. The
/// text is read as the fork's npm `jsonc-parser` `parseTree` with `allowTrailingComma` reads it (`parse_json` with
/// comments and trailing commas), and like the fork any error in it links nothing. A key that repeats counts once,
/// at its first place (`findNodeAtLocation`). No nodes are added.
pub(crate) fn add_shopify_sections(out: &mut LiquidOut) {
    let Some(values) = parse_json(out.units, true) else { return };
    let Some(sections) = values.last().and_then(|root| first_property(&values, root, "sections")) else { return };
    let JsonKind::Object(entries) = &sections.kind else { return };
    let mut seen = HashSet::new();
    for &(_, at) in entries {
        let Some(section_type) = first_property(&values, &values[at], "type") else { continue };
        let JsonKind::String(name) = &section_type.kind else { continue };
        if !seen.insert(name.clone()) {
            continue;
        }
        let (line, column) = liquid_position(&out.starts, section_type.offset);
        let target = format!("sections/{}.liquid", String::from_utf16_lossy(name));
        out.result.unresolved_references.push(bare_ref(&out.file_id, target, EdgeKind::References, line, column));
    }
}

/// The value of the first `key` property of the object `value`, as `findNodeAtLocation` finds it; None when
/// `value` is not an object or has no such key.
fn first_property<'a>(values: &'a [JsonValue], value: &JsonValue, key: &str) -> Option<&'a JsonValue> {
    let JsonKind::Object(props) = &value.kind else { return None };
    let key: Vec<u16> = key.encode_utf16().collect();
    props.iter().find(|(k, _)| *k == key).map(|&(_, at)| &values[at])
}
