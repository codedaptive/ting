// codechi:test zit
//! A bare-script file through the real cfscript extraction (a zone integration test: it runs the walker).

mod integration {
    use super::super::CfmlExtractor;
    use ::shared::{Language, NodeKind};

    #[test]
    fn zit_a_bare_script_component_is_named_after_its_file_with_the_walkers_file_node() {
        let source = "component {\n function save() { helper(); }\n}\n";
        let mut extractor = CfmlExtractor::new("svc/UserService.cfc", source, Language::Cfml, 0);
        extractor.extract_bare_script();
        let nodes: Vec<(NodeKind, &str)> = extractor.result.nodes.iter().map(|n| (n.kind, n.qualified_name.as_str())).collect();
        assert_eq!(
            nodes,
            [
                (NodeKind::File, "svc/UserService.cfc"),
                (NodeKind::Class, "svc/UserService.cfc::UserService"),
                (NodeKind::Method, "UserService::save"),
            ]
        );
        assert_eq!(extractor.result.nodes[0].id, "file:svc/UserService.cfc");
    }
}
