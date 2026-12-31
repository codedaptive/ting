// codechi:test zit
//! Generic tags: a top-level interface is extracted whole; a loop's condition is an expression.

mod integration {
    use super::super::test_support::{nodes, with_first};
    use super::super::CfmlExtractor;
    use ::shared::{Language, NodeKind};

    #[test]
    fn zit_a_loop_condition_is_recorded_and_the_children_are_still_walked() {
        let source = "<cfloop condition=\"hasNext()\"><cfset x = 1></cfloop>";
        let mut extractor = CfmlExtractor::new("p.cfm", source, Language::Cfml, 0);
        let handled = with_first(source, "cf_tag", |tag| extractor.visit_cf_tag(tag, "scope", None, true));
        assert!(!handled);
        let recorded: Vec<(&str, &str)> =
            extractor.tag_expressions.iter().map(|e| (&source[e.start_byte..e.end_byte], e.scope_id.as_str())).collect();
        assert_eq!(recorded, [("hasNext()", "scope")]);
    }

    #[test]
    fn zit_an_interface_is_extracted_only_at_declaration_scope_outside_a_class() {
        let source = "<cfinterface>\n</cfinterface>";
        for (decl_scope, parent_class, expected) in [(true, None, true), (false, None, false), (true, Some("C"), false)] {
            let mut extractor = CfmlExtractor::new("I.cfc", source, Language::Cfml, 0);
            let handled = with_first(source, "cf_tag", |tag| extractor.visit_cf_tag(tag, "scope", parent_class, decl_scope));
            assert_eq!(handled, expected);
            let interfaces = nodes(&extractor).iter().filter(|n| n.0 == NodeKind::Interface).count();
            assert_eq!(interfaces, usize::from(expected));
        }
    }
}
