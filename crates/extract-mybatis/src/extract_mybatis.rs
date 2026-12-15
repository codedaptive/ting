//! `extract_mybatis`: the fork's `MyBatisExtractor` (`src/extraction/mybatis-extractor.ts`), the extractor for
//! every XML file.

use std::time::Instant;

use ::source_model::js::js_view;
use ::source_model::js::line_number;
use ::source_model::js::line_starts;
use ::extract_base::markup::bare_ref;
use ::extract_base::markup::contains_edge;
use ::extract_base::markup::markup_file_node;
use ::extract_base::markup::now_ms;
use super::{
    find_mapper_root, include_refids, include_target, quoted_attr, scan_statements, statement_node, strip_xml_comments,
};
use ::shared_model::EdgeKind;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

/// The extraction of the XML file `file_path` with text `source`. Every file gets its file node (`markup_file_node`).
/// A MyBatis 3 `<mapper namespace>` or iBatis 2 `<sqlMap>` file also gets a method node per statement element with
/// an `id` (`<select>`, `<insert>`, `<update>`, `<delete>`, `<sql>`, and for iBatis `<statement>` and
/// `<procedure>`), each with a `contains` edge from the file node, and a `references` reference (column 0) from the
/// statement to every `<include refid>` in it. Any other XML (Maven, Spring, log4j) gets the file node alone.
/// XML comments are blanked first (`strip_xml_comments`), so commented-out statements and includes give nothing.
/// Offsets are UTF-16 units, as in the fork; nothing here fails, so `errors` stays empty. `duration_ms` is the wall
/// time of the whole call.
pub fn extract_mybatis(file_path: &str, source: &str) -> ExtractionResult {
    let started = Instant::now();
    let now = now_ms();
    let units = strip_xml_comments(&source.encode_utf16().collect::<Vec<u16>>());
    let view = js_view(&units);
    let file = markup_file_node(file_path, &view, Language::Xml, now);
    let file_id = file.id.clone();
    let mut result = ExtractionResult { nodes: vec![file], ..ExtractionResult::default() };
    if let Some(root) = find_mapper_root(&units, &view) {
        let starts = line_starts(&view);
        for stmt in scan_statements(&view, &root) {
            let Some(id) = quoted_attr(&units[stmt.attrs.clone()], "id") else { continue };
            let node = statement_node(file_path, &units, &root.namespace, &id, &stmt, &starts, now);
            result.edges.push(contains_edge(&file_id, &node.id));
            for (at, refid) in include_refids(&units[stmt.body.clone()]) {
                let line = line_number(&starts, stmt.body.start + at);
                let name = include_target(&root.namespace, &refid);
                result.unresolved_references.push(bare_ref(&node.id, name, EdgeKind::References, line, 0));
            }
            result.nodes.push(node);
        }
    }
    result.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    result
}
