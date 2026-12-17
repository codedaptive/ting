// codechi:test zut
//! `<cfinclude>`: an import node in its scope and an `imports` reference from that scope.

mod integration {
    use super::super::test_support::{contains, nodes, refs, walked};
    use ::shared::{EdgeKind, NodeKind};

    #[test]
    fn zit_includes_are_qualified_under_their_scope() {
        let source = "<cfinclude template=\"top.cfm\">\n<cfcomponent>\n<cfinclude template=\" comp.cfm \">\n<cffunction name=\"render\"><cfinclude template=\"fn.cfm\" /></cffunction>\n</cfcomponent>\n";
        let extractor = walked("app/core/baseform.cfc", source);
        let imports: Vec<(&str, u32)> =
            nodes(&extractor).into_iter().filter(|n| n.0 == NodeKind::Import).map(|n| (n.1, n.2)).collect();
        assert_eq!(imports, [("top.cfm", 1), ("baseform::comp.cfm", 3), ("baseform::render::fn.cfm", 4)]);
        assert_eq!(
            refs(&extractor, EdgeKind::Imports),
            [
                ("top.cfm", "app/core/baseform.cfc", 1),
                ("comp.cfm", "app/core/baseform.cfc::baseform", 3),
                ("fn.cfm", "baseform::render", 4),
            ]
        );
        assert!(contains(&extractor).contains(&("baseform::render", "baseform::render::fn.cfm")));
        let fn_import = extractor.result.nodes.iter().find(|n| n.name == "fn.cfm").unwrap();
        assert_eq!(fn_import.signature.as_deref(), Some("<cfinclude template=\"fn.cfm\" />"));
    }

    #[test]
    fn zit_runtime_and_empty_templates_give_nothing() {
        let source = "<cfinclude template=\"#v#\">\n<cfinclude template=\"#d#/x.cfm\">\n<cfinclude template=\" \">\n<cfinclude file=\"a.cfm\">\n";
        let extractor = walked("p.cfm", source);
        assert_eq!(extractor.result.nodes.len(), 1);
        assert!(extractor.result.unresolved_references.is_empty());
    }
}
