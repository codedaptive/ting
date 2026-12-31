// codechi:test zit
//! `<cfquery>` bodies through the real cfquery extraction (zone integration tests: they run the walker).

mod integration {
    use super::super::test_support::with_first;
    use super::super::CfmlExtractor;
    use ::shared::Language;

    #[test]
    fn zit_hash_calls_in_sql_belong_to_the_enclosing_scope_at_file_lines() {
        let source = "<cffunction name=\"getPages\">\n<cfquery name=\"q\">\nSELECT *\nWHERE id = #getSiteId()#\n</cfquery>\n</cffunction>\n";
        let mut extractor = CfmlExtractor::new("dao.cfc", source, Language::Cfml, 0);
        with_first(source, "cf_query_tag", |tag| extractor.delegate_query_tag(tag, "fn-id"));
        let calls: Vec<(&str, &str, u32)> = extractor
            .result
            .unresolved_references
            .iter()
            .map(|r| (r.reference_name.as_str(), r.from_node_id.as_str(), r.line))
            .collect();
        assert_eq!(calls, [("getSiteId", "fn-id", 4)]);
        assert!(extractor.result.nodes.is_empty() && extractor.result.edges.is_empty());
    }
}
