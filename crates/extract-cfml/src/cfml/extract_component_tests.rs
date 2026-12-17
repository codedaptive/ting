// codechi:test zit
//! `<cfcomponent>`: class node, name, supertypes, span to the close tag, and the resume point.

mod integration {
    use super::super::test_support::{nodes, refs, walked, with_root};
    use super::super::CfmlExtractor;
    use ::shared::{EdgeKind, Language, NodeKind};

    #[test]
    fn zit_a_component_is_an_exported_class_with_its_supertypes() {
        let source = "<cfcomponent extends=\"app.Base\" implements=\"IFoo, IBar\">\n<cffunction name=\"run\"></cffunction>\n</cfcomponent>\n";
        let extractor = walked("model/Catalog.cfc", source);
        assert_eq!(nodes(&extractor)[1], (NodeKind::Class, "model/Catalog.cfc::Catalog", 1, 3));
        let class = &extractor.result.nodes[1];
        assert_eq!((class.is_exported, class.start_column, class.end_column), (Some(true), 0, 56));
        assert_eq!(refs(&extractor, EdgeKind::Extends), [("app.Base", "model/Catalog.cfc::Catalog", 1)]);
        let implements = refs(&extractor, EdgeKind::Implements);
        assert_eq!(implements, [("IFoo", "model/Catalog.cfc::Catalog", 1), ("IBar", "model/Catalog.cfc::Catalog", 1)]);
    }

    #[test]
    fn zit_a_name_attribute_names_the_component_and_an_empty_extends_is_none() {
        let source = "<cfcomponent name=\"Named\" extends=\"\">\n</cfcomponent>\n";
        let extractor = walked("x/File.cfc", source);
        assert_eq!(nodes(&extractor)[1].1, "x/File.cfc::Named");
        assert!(refs(&extractor, EdgeKind::Extends).is_empty());
    }

    #[test]
    fn zit_extract_component_returns_the_close_tag_or_the_last_sibling() {
        let closed = "<cfcomponent>\n<cfset x = 1>\n</cfcomponent>\n<p>after</p>";
        let mut extractor = CfmlExtractor::new("C.cfc", closed, Language::Cfml, 0);
        let last = with_root(closed, |root| extractor.extract_component(root.named_child(0).unwrap(), "file").kind());
        assert_eq!(last, "cf_component_close_tag");
        let open = "<cfcomponent>\n<cffunction name=\"a\"></cffunction>\n";
        let mut extractor = CfmlExtractor::new("C.cfc", open, Language::Cfml, 0);
        let last = with_root(open, |root| extractor.extract_component(root.named_child(0).unwrap(), "file").kind());
        assert_eq!(last, "cf_function_tag");
        assert_eq!((extractor.result.nodes[0].end_line, extractor.result.nodes[1].kind), (2, NodeKind::Method));
    }
}
