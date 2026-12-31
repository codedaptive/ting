// codechi:test zit
//! Nested tags are visited at any depth with the scope and class passed down.

mod integration {
    use super::super::test_support::with_first;
    use super::super::CfmlExtractor;
    use ::shared::Language;

    #[test]
    fn zit_nested_tags_at_any_depth_are_visited_in_the_given_scope() {
        let source = "<cftry><cfif a><cfloop condition=\"more()\"><cfreturn d()></cfloop></cfif></cftry>";
        let mut extractor = CfmlExtractor::new("p.cfm", source, Language::Cfml, 0);
        with_first(source, "cf_tag", |tag| extractor.delegate_nested_tags(tag, "fn", None, false));
        let recorded: Vec<(&str, &str)> =
            extractor.tag_expressions.iter().map(|e| (&source[e.start_byte..e.end_byte], e.scope_id.as_str())).collect();
        assert_eq!(recorded, [("more()", "fn"), ("d()", "fn")]);
    }

    #[test]
    fn zit_the_class_rides_along_so_nested_functions_are_its_methods() {
        let source = "<cfsilent><cffunction name=\"m\"></cffunction></cfsilent>";
        let mut extractor = CfmlExtractor::new("C.cfc", source, Language::Cfml, 0);
        with_first(source, "cf_tag", |tag| extractor.delegate_nested_tags(tag, "class-id", Some("C"), true));
        let method = &extractor.result.nodes[0];
        assert_eq!((method.kind, method.qualified_name.as_str()), (::shared::NodeKind::Method, "C::m"));
        assert_eq!((extractor.result.edges[0].source.as_str(), extractor.result.edges[0].target.as_str()), ("class-id", method.id.as_str()));
    }
}
