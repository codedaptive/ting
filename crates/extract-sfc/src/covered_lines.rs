//! `covered_lines`: the `coveredRanges` the fork's Svelte, Vue and Astro template scans skip.

use ::source_model::js::line_number;
use ::source_model::js::line_starts;
use extract_base::components::body_elements;

/// The 0-based `(first, last)` lines, both inclusive, of every `<script>` and `<style>` element with a body
/// in the file whose `js_view` is `view`. A self-closing element covers nothing; its attributes are markup.
pub fn covered_lines(view: &[u8]) -> Vec<(u32, u32)> {
    let starts = line_starts(view);
    body_elements(view)
        .into_iter()
        .map(|range| (line_number(&starts, range.start) - 1, line_number(&starts, range.end) - 1))
        .collect()
}
