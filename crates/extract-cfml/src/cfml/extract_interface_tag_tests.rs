// codechi:test zut
//! `<cfinterface>`: an exported interface named like a component, its extends list and its methods.

mod integration {
    use super::super::test_support::{contains, nodes, refs, walked};
    use ::shared::{EdgeKind, NodeKind};

    #[test]
    fn zit_an_interface_tag_is_an_interface_with_methods_and_extends_references() {
        let source = "<cfinterface extends=\"IBase, IOther\">\n<cffunction name=\"search\" access=\"public\"></cffunction>\n</cfinterface>\n";
        let extractor = walked("model/ISearchable.cfc", source);
        assert_eq!(
            nodes(&extractor)[1..],
            [(NodeKind::Interface, "model/ISearchable.cfc::ISearchable", 1, 3), (NodeKind::Method, "ISearchable::search", 2, 2)]
        );
        assert_eq!(extractor.result.nodes[1].is_exported, Some(true));
        let owner = "model/ISearchable.cfc::ISearchable";
        assert_eq!(refs(&extractor, EdgeKind::Extends), [("IBase", owner, 1), ("IOther", owner, 1)]);
        assert_eq!(contains(&extractor), [("model/ISearchable.cfc", owner), (owner, "ISearchable::search")]);
    }

    #[test]
    fn zit_an_interface_name_attribute_names_it() {
        let extractor = walked("I.cfc", "<cfinterface name=\"IReal\">\n</cfinterface>\n");
        assert_eq!(nodes(&extractor)[1].1, "I.cfc::IReal");
    }
}
