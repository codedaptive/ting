// codechi:test zit
use super::FindRelevantContextOptions;
use ::shared::NodeKind;

fn with_kinds(node_kinds: Option<Vec<NodeKind>>) -> FindRelevantContextOptions {
    FindRelevantContextOptions {
        node_kinds,
        ..Default::default()
    }
}

#[test]
fn explicit_empty_kinds_use_the_pinned_text_fallback_in_order() {
    assert_eq!(
        with_kinds(Some(Vec::new())).text_node_kinds(),
        &[
            NodeKind::File,
            NodeKind::Module,
            NodeKind::Class,
            NodeKind::Struct,
            NodeKind::Union,
            NodeKind::Interface,
            NodeKind::Trait,
            NodeKind::Protocol,
            NodeKind::Function,
            NodeKind::Method,
            NodeKind::Property,
            NodeKind::Field,
            NodeKind::Variable,
            NodeKind::Constant,
            NodeKind::Enum,
            NodeKind::EnumMember,
            NodeKind::TypeAlias,
            NodeKind::Namespace,
            NodeKind::Export,
            NodeKind::Route,
            NodeKind::Component,
        ]
    );
}

#[test]
fn explicit_empty_kinds_leave_the_ordinary_channels_unrestricted() {
    assert!(with_kinds(Some(Vec::new()))
        .ordinary_node_kinds()
        .is_empty());
}

#[test]
fn unset_kinds_match_the_ordinary_high_value_defaults() {
    let options = with_kinds(None);
    assert_eq!(options.text_node_kinds(), options.ordinary_node_kinds());
    assert!(!options.text_node_kinds().contains(&NodeKind::File));
}

#[test]
fn explicit_kinds_are_used_unchanged() {
    assert_eq!(
        with_kinds(Some(vec![NodeKind::Import])).text_node_kinds(),
        &[NodeKind::Import]
    );
}
