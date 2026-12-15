//! `extract_liquid`: the fork's `LiquidExtractor` (`src/extraction/liquid-extractor.ts`).

use std::time::Instant;

use ::source_model::js::js_view;
use ::source_model::js::line_starts;
use ::extract_base::markup::markup_file_node;
use ::extract_base::markup::now_ms;
use super::{
    add_schemas, add_shopify_sections, add_tag_reference, add_variable, capture_name_end, find_tag_occurrences,
    group_text, silent_regions, LiquidOut,
};
use ::kernel::ids::NodeIdAllocator;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

/// The quoted name of a `render`, `include`, `section` or `sections` tag.
const QUOTED_NAME: &str = r#"['"]([^'"]+)['"]"#;

/// The extraction of the Liquid file `file_path` with text `source`. Every file gets its file node
/// (`markup_file_node`). A path ending in `.json` is a Shopify JSON template or section group: it adds the
/// references to the sections it lists (`add_shopify_sections`) and nothing else. Any other file adds, in this
/// order: each `render` and `include` tag (an import and a component node, and a reference to
/// `snippets/<name>.liquid`), each `section` and `sections` tag (the same, to `sections/<name>.liquid`, or the
/// section group `sections/<name>.json`), each schema block (`add_schemas`), each `assign` and then each `capture`
/// (a variable node). Variable names allow word units and hyphens; capture quotes and a bare capture's trim marker
/// are not part of its name. Tags are read in both spellings and skipped in silent regions (`find_tag_occurrences`).
/// Offsets are UTF-16 units, as in the fork; nothing here fails, so `errors` stays empty (the fork records a
/// `parse_error` when its recursive JSON reader runs out of stack on a template nested thousands deep; ours reads any
/// depth). `duration_ms` is the wall time of the whole call.
pub fn extract_liquid(file_path: &str, source: &str) -> ExtractionResult {
    let started = Instant::now();
    let units: Vec<u16> = source.encode_utf16().collect();
    let view = js_view(&units);
    let now = now_ms();
    let file = markup_file_node(file_path, &view, Language::Liquid, now);
    let mut out = LiquidOut {
        file_path,
        units: &units,
        starts: line_starts(&view),
        file_id: file.id.clone(),
        now,
        ids: NodeIdAllocator::default(),
        result: ExtractionResult { nodes: vec![file], ..ExtractionResult::default() },
    };
    if file_path.ends_with(".json") {
        add_shopify_sections(&mut out);
    } else {
        let silent = silent_regions(&view);
        for occurrence in find_tag_occurrences(&view, &silent, "render|include", QUOTED_NAME) {
            let name = group_text(&units, &occurrence, 1).unwrap_or_default();
            add_tag_reference(&mut out, &occurrence, format!("snippets/{name}.liquid"));
        }
        for occurrence in find_tag_occurrences(&view, &silent, "sections?", QUOTED_NAME) {
            let name = group_text(&units, &occurrence, 1).unwrap_or_default();
            let group = group_text(&units, &occurrence, 0).as_deref() == Some("sections");
            let extension = if group { "json" } else { "liquid" };
            add_tag_reference(&mut out, &occurrence, format!("sections/{name}.{extension}"));
        }
        add_schemas(&mut out, &view, &silent);
        for occurrence in find_tag_occurrences(&view, &silent, "assign", r"(\w[\w-]*)\s*=") {
            if let Some(name) = group_text(&units, &occurrence, 1) {
                add_variable(&mut out, &name, &occurrence);
            }
        }
        // Captures come after assigns, so an assign keeps its id when a capture of the same name shares its line.
        // The regex crate has no lookahead: capture_name_end supplies the fork's lazy bare-name end and boundary.
        for mut occurrence in
            find_tag_occurrences(&view, &silent, "capture", r#"(?:'(\w[\w-]*)'|"(\w[\w-]*)"|(\w[\w-]*))"#)
        {
            let Some(end) = capture_name_end(&view, &occurrence) else { continue };
            let Some(&(start, _)) = occurrence.groups.iter().skip(1).flatten().next() else { continue };
            if occurrence.groups[3].is_some() {
                occurrence.len = end - occurrence.index;
            }
            add_variable(&mut out, &String::from_utf16_lossy(&units[start..end]), &occurrence);
        }
    }
    out.result.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    out.result
}
