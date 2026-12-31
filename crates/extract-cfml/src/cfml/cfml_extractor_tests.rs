// codechi:test zut
use super::CfmlExtractor;
use ::shared::Language;

#[test]
fn zut_constructor_initializes_extractor_state() {
    let mut extractor = CfmlExtractor::new("src/example.cfs", "é\nnext", Language::Cfscript, 42);

    assert_eq!(extractor.file_path, "src/example.cfs", "file_path");
    assert_eq!(extractor.source, "é\nnext", "source");
    assert_eq!(extractor.language, Language::Cfscript, "language");
    assert_eq!(extractor.now, 42, "now");
    assert_eq!(extractor.line_starts, vec![0, 3], "line_starts");
    assert!(extractor.result.nodes.is_empty(), "result.nodes");
    assert!(extractor.result.edges.is_empty(), "result.edges");
    assert!(
        extractor.result.unresolved_references.is_empty(),
        "result.unresolved_references"
    );
    assert!(extractor.result.errors.is_empty(), "result.errors");
    assert!(extractor.tag_expressions.is_empty(), "tag_expressions");
    assert_eq!(
        extractor
            .node_ids
            .generate("src/a.ts", "function", "foo", 3, 24),
        "function:bfb15544fed707794274a5c61006ea7b",
        "node_ids starts fresh"
    );
}
