// codechi:test zut
//! Which tag-markup nodes are recorded as expressions, and declaration scope through ERROR nodes.

mod integration {
    use super::super::test_support::{nodes, walked};
    use ::shared::NodeKind;

    #[test]
    fn zit_expressions_in_tag_position_are_recorded_and_markup_is_not() {
        let source = "<cfcomponent>\n<cffunction name=\"a\">\n<cfset var q = b(1)>\n<cfif c(2)><cfelseif second()></cfif>\n<cfreturn d()>\n<cfif ready>x</cfif>\n<cfoutput>#render()# #name#</cfoutput>\n<cflog text=\"#dsn()#\">\n</cffunction>\n<cfset init()>\n</cfcomponent>\n";
        let extractor = walked("S.cfc", source);
        let recorded: Vec<(&str, &str)> = extractor
            .tag_expressions
            .iter()
            .map(|e| {
                let scope = extractor.result.nodes.iter().find(|n| n.id == e.scope_id).unwrap();
                (&source[e.start_byte..e.end_byte], scope.qualified_name.as_str())
            })
            .collect();
        assert_eq!(
            recorded,
            [
                ("q = b(1)", "S::a"),
                ("c(2)", "S::a"),
                ("second()", "S::a"),
                ("d()", "S::a"),
                ("render()", "S::a"),
                ("dsn()", "S::a"),
                ("init()", "S.cfc::S"),
            ]
        );
    }

    #[test]
    fn zit_functions_behind_an_error_node_are_not_declared() {
        // The parser reads this as one ERROR node holding the cffunction.
        let source = "<cfif x>\n<cffunction name=\"lost\"></cffunction>\n</cfelse>\n";
        let extractor = walked("page.cfm", source);
        assert!(nodes(&extractor).iter().all(|n| n.0 == NodeKind::File), "{:?}", nodes(&extractor));
    }
}
