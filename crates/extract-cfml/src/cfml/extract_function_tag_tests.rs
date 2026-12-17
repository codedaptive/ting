// codechi:test zut
//! `<cffunction>`: method or function, visibility from `access`, return type, and unnamed tags.

mod integration {
    use super::super::test_support::{nodes, walked};
    use ::shared::{NodeKind, Visibility};

    #[test]
    fn zit_access_gives_visibility_and_returntype_the_return_type() {
        let source = "<cfcomponent>\n<cffunction name=\"a\" access=\"private\" returntype=\"query\"></cffunction>\n<cffunction name=\"b\" access=\"package\"></cffunction>\n<cffunction name=\"c\" access=\"remote\"></cffunction>\n<cffunction name=\"d\"></cffunction>\n<cffunction name=\"e\" access=\"#x#\" returntype=\"#y#\"></cffunction>\n</cfcomponent>\n";
        let extractor = walked("S.cfc", source);
        let got: Vec<(&str, Option<Visibility>, Option<&str>)> = extractor.result.nodes[2..]
            .iter()
            .map(|n| (n.name.as_str(), n.visibility, n.return_type.as_deref()))
            .collect();
        assert_eq!(
            got,
            [
                ("a", Some(Visibility::Private), Some("query")),
                ("b", Some(Visibility::Internal), None),
                ("c", Some(Visibility::Public), None),
                ("d", None, None),
                ("e", None, Some("")),
            ]
        );
    }

    #[test]
    fn zit_an_unnamed_function_tag_declares_nothing_and_a_nested_one_is_skipped() {
        let source = "<cffunction></cffunction>\n<cffunction name=\"\"></cffunction>\n<cffunction name=\"outer\">\n<cfif x><cffunction name=\"inner\"></cffunction></cfif>\n</cffunction>\n";
        let extractor = walked("p.cfm", source);
        assert_eq!(nodes(&extractor)[1..], [(NodeKind::Function, "p.cfm::outer", 3, 5)]);
    }
}
