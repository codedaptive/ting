use crate::*;

#[test]
fn a_component_is_an_exported_class_with_its_supertypes() {
    let source = "<cfcomponent extends=\"app.Base\" implements=\"IFoo, IBar\">\n<cffunction name=\"run\"></cffunction>\n</cfcomponent>\n";
    let extractor = walked("model/Catalog.cfc", source);
    assert_eq!(nodes(&extractor)[1], (NodeKind::Class, "model/Catalog.cfc::Catalog", 1, 3));
    let class = &extractor.nodes[1];
    assert_eq!((class.is_exported, class.start_column, class.end_column), (Some(true), 0, 56));
    assert_eq!(refs(&extractor, EdgeKind::Extends), [("app.Base", "model/Catalog.cfc::Catalog", 1)]);
    let implements = refs(&extractor, EdgeKind::Implements);
    assert_eq!(implements, [("IFoo", "model/Catalog.cfc::Catalog", 1), ("IBar", "model/Catalog.cfc::Catalog", 1)]);
}

#[test]
fn a_name_attribute_names_the_component_and_an_empty_extends_is_none() {
    let source = "<cfcomponent name=\"Named\" extends=\"\">\n</cfcomponent>\n";
    let extractor = walked("x/File.cfc", source);
    assert_eq!(nodes(&extractor)[1].1, "x/File.cfc::Named");
    assert!(refs(&extractor, EdgeKind::Extends).is_empty());
}

#[test]
fn an_interface_tag_is_an_interface_with_methods_and_extends_references() {
    let source = "<cfinterface extends=\"IBase, IOther\">\n<cffunction name=\"search\" access=\"public\"></cffunction>\n</cfinterface>\n";
    let extractor = walked("model/ISearchable.cfc", source);
    assert_eq!(
        nodes(&extractor)[1..],
        [(NodeKind::Interface, "model/ISearchable.cfc::ISearchable", 1, 3), (NodeKind::Method, "ISearchable::search", 2, 2)]
    );
    assert_eq!(extractor.nodes[1].is_exported, Some(true));
    let owner = "model/ISearchable.cfc::ISearchable";
    assert_eq!(refs(&extractor, EdgeKind::Extends), [("IBase", owner, 1), ("IOther", owner, 1)]);
    assert_eq!(contains(&extractor), [("model/ISearchable.cfc", owner), (owner, "ISearchable::search")]);
}

#[test]
fn an_interface_name_attribute_names_it() {
    let extractor = walked("I.cfc", "<cfinterface name=\"IReal\">\n</cfinterface>\n");
    assert_eq!(nodes(&extractor)[1].1, "I.cfc::IReal");
}

#[test]
fn access_gives_visibility_and_returntype_the_return_type() {
    let source = "<cfcomponent>\n<cffunction name=\"a\" access=\"private\" returntype=\"query\"></cffunction>\n<cffunction name=\"b\" access=\"package\"></cffunction>\n<cffunction name=\"c\" access=\"remote\"></cffunction>\n<cffunction name=\"d\"></cffunction>\n<cffunction name=\"e\" access=\"#x#\" returntype=\"#y#\"></cffunction>\n</cfcomponent>\n";
    let extractor = walked("S.cfc", source);
    let got: Vec<(&str, Option<Visibility>, Option<&str>)> =
        extractor.nodes[2..].iter().map(|n| (n.name.as_str(), n.visibility, n.return_type.as_deref())).collect();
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
fn an_unnamed_function_tag_declares_nothing_and_a_nested_one_is_skipped() {
    let source = "<cffunction></cffunction>\n<cffunction name=\"\"></cffunction>\n<cffunction name=\"outer\">\n<cfif x><cffunction name=\"inner\"></cffunction></cfif>\n</cffunction>\n";
    let extractor = walked("p.cfm", source);
    assert_eq!(nodes(&extractor)[1..], [(NodeKind::Function, "p.cfm::outer", 3, 5)]);
}

#[test]
fn a_components_body_siblings_are_visited_once_as_its_methods() {
    let source =
        "<cfcomponent>\n<cffunction name=\"a\"></cffunction>\n</cfcomponent>\n<cffunction name=\"after\"></cffunction>\n";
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
