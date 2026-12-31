// codechi:test zit
//! `<cfscript>` bodies through the real cfscript extraction (zone integration tests: they run the walker).

mod integration {
    use super::super::test_support::{nodes, refs, with_first};
    use super::super::CfmlExtractor;
    use ::shared::{EdgeKind, Language, NodeKind};

    #[test]
    fn zit_a_component_scope_script_declares_methods_at_file_lines() {
        let source = "<cfcomponent>\n<cfscript>\nfunction configure() { var x = helper(); return x; }\n</cfscript>\n</cfcomponent>\n";
        let mut extractor = CfmlExtractor::new("mod/ModuleConfig.cfc", source, Language::Cfml, 0);
        with_first(source, "cf_script_tag", |tag| extractor.delegate_script_tag(tag, "class-id", Some("ModuleConfig")));
        assert_eq!(nodes(&extractor), [(NodeKind::Method, "ModuleConfig::configure", 3, 3)]);
        let call = &extractor.result.unresolved_references[0];
        assert_eq!((call.reference_name.as_str(), call.line), ("helper", 3));
        assert_eq!(call.from_node_id, extractor.result.nodes[0].id);
    }

    #[test]
    fn zit_a_function_body_script_gives_its_calls_to_the_function() {
        let source = "<cffunction name=\"build\">\n<cfscript>\nvar total = sum(1);\nlog(total);\n</cfscript>\n</cffunction>\n";
        let mut extractor = CfmlExtractor::new("p.cfm", source, Language::Cfml, 0);
        with_first(source, "cf_script_tag", |tag| extractor.delegate_script_tag(tag, "fn-id", None));
        let calls: Vec<(&str, &str, u32)> = extractor
            .result
            .unresolved_references
            .iter()
            .map(|r| (r.reference_name.as_str(), r.from_node_id.as_str(), r.line))
            .collect();
        assert_eq!(calls, [("sum", "fn-id", 3), ("log", "fn-id", 4)]);
        assert!(extractor.result.errors.is_empty());
        assert!(refs(&extractor, EdgeKind::Imports).is_empty());
    }

    #[test]
    fn zit_a_broken_script_body_is_a_partial_parse_of_its_tag() {
        let source = "<cffunction name=\"b\">\n\t<cfscript>\n\t\tdoThing(1, ;\n\t</cfscript>\n</cffunction>\n";
        let mut extractor = CfmlExtractor::new("svc.cfc", source, Language::Cfml, 0);
        with_first(source, "cf_script_tag", |tag| extractor.delegate_script_tag(tag, "fn-id", None));
        let codes: Vec<(Option<&str>, Option<u32>)> = extractor.result.errors.iter().map(|e| (e.code.as_deref(), e.line)).collect();
        assert_eq!(codes, [(Some("partial_parse"), Some(2))]);
    }
}
