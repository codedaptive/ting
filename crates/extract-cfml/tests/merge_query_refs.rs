//! A query body's references join the file, re-owned when the body's file node owned them.

use ::extract_base::markup::{bare_ref, markup_node};
use ::shared_model::{EdgeKind, ExtractionResult, Language, NodeKind};
use extract_cfml::blocks::BlockTarget;

#[test]
fn merge_query_refs_moves_lines_and_reowns_file_level_calls() {
    let mut result_file = shared_model::ExtractionResult::default();
    let mut extractor = BlockTarget { file_path: "dao.cfc", language: Language::Cfml, result: &mut result_file };
    let file =
        markup_node("file:dao.cfc".into(), NodeKind::File, "dao.cfc", "dao.cfc".into(), "dao.cfc", Language::Cfquery, 0);
    let result = ExtractionResult {
        nodes: vec![file],
        unresolved_references: vec![
            bare_ref("file:dao.cfc", "getSiteId".into(), EdgeKind::Calls, 2, 4),
            bare_ref("", "orphan".into(), EdgeKind::Calls, 1, 0),
            bare_ref("other", "kept".into(), EdgeKind::Calls, 1, 0),
        ],
        ..ExtractionResult::default()
    };
    extractor.merge_query_refs(result, 6, "fn-id");
    let got: Vec<(&str, &str, u32, u32)> = extractor
        .result
        .unresolved_references
        .iter()
        .map(|r| (r.reference_name.as_str(), r.from_node_id.as_str(), r.line, r.column))
        .collect();
    assert_eq!(got, [("getSiteId", "fn-id", 8, 4), ("orphan", "fn-id", 7, 0), ("kept", "other", 7, 0)]);
    assert!(extractor.result.unresolved_references.iter().all(|r| r.file_path.as_deref() == Some("dao.cfc")));
    assert!(extractor.result.unresolved_references.iter().all(|r| r.language == Some(Language::Cfml)));
    assert!(extractor.result.nodes.is_empty() && extractor.result.edges.is_empty());
}
