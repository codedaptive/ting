// codechi:test zit
//! The entry point routes bare-script and tag-based files (zone integration tests: both run the walker).

mod integration {
    use super::super::extract_cfml;
    use ::shared::{Language, NodeKind};

    #[test]
    fn zit_bare_script_files_take_the_walkers_file_node_and_tag_files_their_own() {
        let script = extract_cfml("S.cfc", "component {\n function f() {}\n}\n", Language::Cfml);
        assert_eq!(script.nodes[0].id, "file:S.cfc");
        let tags = extract_cfml("S.cfc", "<cfcomponent>\n</cfcomponent>\n", Language::Cfml);
        assert_eq!(tags.nodes[0].id, ::kernel::ids::node_id("S.cfc", "file", "S.cfc", 1));
        for result in [script, tags] {
            let kinds: Vec<NodeKind> = result.nodes.iter().map(|n| n.kind).collect();
            assert_eq!(kinds[..2], [NodeKind::File, NodeKind::Class]);
        }
    }
}
