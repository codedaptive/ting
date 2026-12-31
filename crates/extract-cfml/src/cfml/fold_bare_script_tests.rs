// codechi:test rit
//! A bare-script result renamed after its file and stamped with the file's language.

use super::CfmlExtractor;
use ::extract_base::markup::{bare_ref, markup_node};
use ::shared::{EdgeKind, ExtractionError, ExtractionResult, Language, Node, NodeKind, Severity};

fn node(kind: NodeKind, name: &str, qualified: &str) -> Node {
    markup_node(format!("{kind:?}{name}{qualified}"), kind, name, qualified.into(), "svc/UserService.cfc", Language::Cfscript, 0)
}

#[test]
fn zut_the_anonymous_component_and_its_members_take_the_file_name() {
    let mut extractor = CfmlExtractor::new("svc/UserService.cfc", "", Language::Cfml, 0);
    let result = ExtractionResult {
        nodes: vec![
            node(NodeKind::File, "UserService.cfc", "svc/UserService.cfc"),
            node(NodeKind::Class, "<anonymous>", "<anonymous>"),
            node(NodeKind::Method, "save", "<anonymous>::save"),
            node(NodeKind::Function, "<anonymous>", "<anonymous>::save::<anonymous>"),
            node(NodeKind::Function, "<anonymous>", "<anonymous>"),
            node(NodeKind::Import, "x.cfm", "<anonymousX>::x.cfm"),
        ],
        unresolved_references: vec![bare_ref("m", "helper".into(), EdgeKind::Calls, 2, 0)],
        errors: vec![ExtractionError {
            message: "w".into(),
            file_path: None,
            line: None,
            column: None,
            severity: Severity::Warning,
            code: None,
        }],
        ..ExtractionResult::default()
    };
    extractor.fold_bare_script(result);
    let names: Vec<(&str, &str)> = extractor.result.nodes.iter().map(|n| (n.name.as_str(), n.qualified_name.as_str())).collect();
    assert_eq!(
        names,
        [
            ("UserService.cfc", "svc/UserService.cfc"),
            ("UserService", "svc/UserService.cfc::UserService"),
            ("save", "UserService::save"),
            ("<anonymous>", "UserService::save::<anonymous>"),
            ("<anonymous>", "UserService"),
            ("x.cfm", "<anonymousX>::x.cfm"),
        ]
    );
    assert!(extractor.result.nodes.iter().all(|n| n.language == Language::Cfml));
    assert_eq!(extractor.result.unresolved_references[0].language, Some(Language::Cfml));
    assert_eq!(extractor.result.errors.len(), 1);
}

#[test]
fn zut_an_anonymous_interface_is_renamed_too() {
    let mut extractor = CfmlExtractor::new("ISearchable.cfc", "", Language::Cfml, 0);
    let result = ExtractionResult { nodes: vec![node(NodeKind::Interface, "<anonymous>", "<anonymous>")], ..ExtractionResult::default() };
    extractor.fold_bare_script(result);
    let node = &extractor.result.nodes[0];
    assert_eq!((node.name.as_str(), node.qualified_name.as_str()), ("ISearchable", "ISearchable.cfc::ISearchable"));
}
