//! `extract_dfm`: the fork's `DfmExtractor` (`src/extraction/dfm-extractor.ts`), for Delphi form files.

use super::{dfm_component, dfm_event, dfm_object, is_dfm_end, multi_line_close};
use ::extract_base::markup::{bare_ref, contains_edge, markup_file_node, now_ms};
use ::shared_model::{EdgeKind, ExtractionResult, Language};
use ::source_model::js::{is_js_space, js_view, line_ranges};
use std::time::Instant;

/// The extraction of the DFM or FMX form `file_path` with text `source`, read line by line (split at `\n`): a file
/// node (`markup_file_node`, language Pascal); a component node (`dfm_component`) per `object`, `inherited` or
/// `inline` line, with a `contains` edge from the enclosing component or the file; and a `references` reference at
/// column 0 from the enclosing component (or the file) to each `On<Event> = <Handler>` handler. An `end` line
/// closes the innermost open component there (end line, and end column the line's length); one with none open is
/// ignored. The lines of a multi-line property, from a line ending `= (` or `= <` to the next line ending `)` or
/// `>`, are skipped, so the `end` lines of collection items close nothing. Columns are UTF-16 units, as in the
/// fork. The fork's `catch`, which records a `parse_error`, guards string operations that cannot throw, so
/// `errors` stays empty. `duration_ms` is the wall time of the whole call.
pub fn extract_dfm(file_path: &str, source: &str) -> ExtractionResult {
    let started = Instant::now();
    let now = now_ms();
    let view = js_view(&source.encode_utf16().collect::<Vec<u16>>());
    let file = markup_file_node(file_path, &view, Language::Pascal, now);
    let mut result = ExtractionResult { nodes: vec![file], ..ExtractionResult::default() };
    // Indexes into `result.nodes` of the open blocks, the file node at the bottom.
    let mut stack = vec![0];
    let mut skip_until: Option<u8> = None;
    for (i, &(start, end)) in line_ranges(&view).iter().enumerate() {
        let line = &view[start..end];
        let line_num = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let enclosing = stack[stack.len() - 1];
        if let Some(close) = skip_until {
            if line.iter().rposition(|&b| !is_js_space(b)).is_some_and(|last| line[last] == close) {
                skip_until = None;
            }
        } else if let Some(close) = multi_line_close(line) {
            skip_until = Some(close);
        } else if let Some(spans) = dfm_object(line) {
            let node = dfm_component(file_path, line, spans, line_num, now);
            result.edges.push(contains_edge(&result.nodes[enclosing].id, &node.id));
            stack.push(result.nodes.len());
            result.nodes.push(node);
        } else if let Some(handler) = dfm_event(line) {
            let name = String::from_utf8_lossy(&line[handler]).into_owned();
            let from = &result.nodes[enclosing].id;
            result.unresolved_references.push(bare_ref(from, name, EdgeKind::References, line_num, 0));
        } else if is_dfm_end(line) && stack.len() > 1 {
            stack.pop();
            let node = &mut result.nodes[enclosing];
            (node.end_line, node.end_column) = (line_num, u32::try_from(line.len()).unwrap_or(u32::MAX));
        }
    }
    result.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    result
}
