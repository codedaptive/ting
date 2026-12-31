// codechi:test zut
//! The program walk: components consume their body siblings; template-scope functions are the file's.

mod integration {
    use super::super::test_support::{contains, nodes, walked};
    use ::shared::NodeKind;

    #[test]
    fn zit_a_components_body_siblings_are_visited_once_as_its_methods() {
        let source = "<cfcomponent>\n<cffunction name=\"a\"></cffunction>\n</cfcomponent>\n<cffunction name=\"after\"></cffunction>\n";
        let extractor = walked("m/Svc.cfc", source);
        assert_eq!(
            nodes(&extractor),
            [
                (NodeKind::File, "m/Svc.cfc", 1, 5),
                (NodeKind::Class, "m/Svc.cfc::Svc", 1, 3),
                (NodeKind::Method, "Svc::a", 2, 2),
                (NodeKind::Function, "m/Svc.cfc::after", 4, 4),
            ]
        );
        assert_eq!(
            contains(&extractor),
            [("m/Svc.cfc", "m/Svc.cfc::Svc"), ("m/Svc.cfc::Svc", "Svc::a"), ("m/Svc.cfc", "m/Svc.cfc::after")]
        );
    }

    #[test]
    fn zit_template_scope_functions_inside_wrapper_tags_are_the_files() {
        let source = "<cfsilent>\n<cffunction name=\"helper\"></cffunction>\n</cfsilent>\n";
        let extractor = walked("page.cfm", source);
        assert_eq!(nodes(&extractor)[1], (NodeKind::Function, "page.cfm::helper", 2, 2));
    }
}
