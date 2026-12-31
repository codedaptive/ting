// codechi:test zit
//! Zone integration tests: a tag-based file end to end (its blocks and expressions run the walker), and a parse past
//! its budget (it runs on the parser's progress clock).

mod integration {
    use super::super::test_support::{nodes, refs};
    use super::super::CfmlExtractor;
    use ::shared::{EdgeKind, ExtractionError, Language, NodeKind, Severity};

    #[test]
    fn zit_a_tag_based_file_gets_its_file_node_tag_symbols_and_expression_calls() {
        let source = "<cfcomponent>\n<cffunction name=\"a\">\n<cfset b()>\n</cffunction>\n</cfcomponent>\n";
        let mut extractor = CfmlExtractor::new("m/Svc.cfc", source, Language::Cfml, 0);
        extractor.extract_tag_based();
        assert_eq!(
            nodes(&extractor),
            [(NodeKind::File, "m/Svc.cfc", 1, 6), (NodeKind::Class, "m/Svc.cfc::Svc", 1, 5), (NodeKind::Method, "Svc::a", 2, 4)]
        );
        assert_eq!(refs(&extractor, EdgeKind::Calls), [("b", "Svc::a", 3)]);
        assert!(extractor.result.errors.is_empty());
    }

    #[test]
    fn zit_a_parse_past_its_budget_gives_the_forks_timeout_error_and_no_nodes() {
        // 5,000 lines of 14 units each: 70,000 UTF-16 units, under the 100,000 that would add to the budget, so a base of
        // 0 gives a budget of 0, and long enough for the parser to ask for progress at least once.
        let source = "<cfset a = 1>\n".repeat(5_000);
        assert!(source.encode_utf16().count() < 100_000);
        let mut extractor = CfmlExtractor::new("m/a.cfm", &source, Language::Cfml, 0);
        extractor.parse_timeout_ms = Some(0);
        extractor.extract_tag_based();
        assert!(extractor.result.nodes.is_empty());
        assert_eq!(
            extractor.result.errors,
            [ExtractionError {
                message: "Parse timed out after 0ms".to_string(),
                file_path: None,
                line: None,
                column: None,
                severity: Severity::Error,
                code: Some("parse_error".to_string()),
            }]
        );
    }
}
