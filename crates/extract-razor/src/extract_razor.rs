//! `extract_razor`: the fork's `RazorExtractor` (`src/extraction/razor-extractor.ts`).

use std::time::Instant;

use ::source_model::js::js_view;
use ::extract_base::markup::now_ms;
use extract_base::components::{component_name, component_node};
use super::{razor_block_refs, razor_directive_refs, razor_script_refs, razor_tag_refs};
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

/// The extraction of the Razor view (`.cshtml`) or Blazor component (`.razor`) `file_path` with text `source`:
/// one component node (named for the file without `.razor` or `.cshtml`, any case) and no file node, as the fork
/// gives; then the `references` the component makes: the types of its `@model`, `@inherits`, `@inject` and
/// `@typeof` directives, in a `.razor` file (any case) its component tags and their type arguments, and the
/// references the C# in its `@code`, `@functions` and `@{` blocks makes (`razor_block_refs`: a block the kernel
/// declines gives a warning instead). Nonempty inline `<script>` blocks with an accepted executable type have Razor
/// blanked and contribute references, attributed to the component in each block's JavaScript or TypeScript language;
/// names declared across the blocks suppress references with matching root names. Script errors, including kernel
/// declines, are discarded. No edges. Offsets are UTF-16 units; `duration_ms` is the wall time of the whole call.
pub fn extract_razor(file_path: &str, source: &str) -> ExtractionResult {
    let started = Instant::now();
    let units: Vec<u16> = source.encode_utf16().collect();
    let view = js_view(&units);
    let name = component_name(file_path, &["razor", "cshtml"], true);
    let component = component_node(file_path, &view, Language::Razor, &name, now_ms());
    let id = component.id.clone();
    let mut refs = razor_directive_refs(&view, &id, file_path);
    if file_path.to_lowercase().ends_with(".razor") {
        refs.extend(razor_tag_refs(&view, &id, file_path));
    }
    let blocks = razor_block_refs(file_path, &units, &id);
    refs.extend(blocks.unresolved_references);
    refs.extend(razor_script_refs(file_path, &units, &id).unresolved_references);
    ExtractionResult {
        nodes: vec![component],
        unresolved_references: refs,
        errors: blocks.errors,
        duration_ms: started.elapsed().as_secs_f64() * 1000.0,
        ..ExtractionResult::default()
    }
}
