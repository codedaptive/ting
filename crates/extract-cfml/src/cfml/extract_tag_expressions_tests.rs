// codechi:test zit
//! Tag expressions through the real cfscript extraction (zone integration tests: they run the walker).

mod integration {
    use super::super::test_support::with_root;
    use super::super::CfmlExtractor;
    use ::shared::Language;

    #[test]
    fn zit_tag_expression_calls_come_back_at_file_positions_owned_by_their_scope() {
        let source = "<cfset x = b(1)><cfif c(2)></cfif>\n<cfoutput>#d()#</cfoutput>\n";
        let mut extractor = CfmlExtractor::new("p.cfm", source, Language::Cfml, 0);
        with_root(source, |root| {
            let set = root.named_child(0).unwrap().named_child(0).unwrap();
            extractor.add_tag_expression(set, "s1");
            let condition = root.named_child(1).unwrap().named_child(0).unwrap();
            extractor.add_tag_expression(condition, "s2");
            let hash = root.named_child(2).unwrap().named_child(0).unwrap().named_child(0).unwrap();
            extractor.add_tag_expression(hash, "s3");
        });
        extractor.extract_tag_expressions();
        let got: Vec<(&str, &str, u32, u32)> = extractor
            .result
            .unresolved_references
            .iter()
            .map(|r| (r.reference_name.as_str(), r.from_node_id.as_str(), r.line, r.column))
            .collect();
        assert_eq!(got, [("b", "s1", 1, 11), ("c", "s2", 1, 22), ("d", "s3", 2, 11)]);
        assert!(extractor.result.nodes.is_empty());
    }

    #[test]
    fn zit_no_recorded_expressions_extract_nothing() {
        let mut extractor = CfmlExtractor::new("p.cfm", "<p>x</p>", Language::Cfml, 0);
        extractor.extract_tag_expressions();
        assert!(extractor.result.unresolved_references.is_empty() && extractor.result.errors.is_empty());
    }
}
