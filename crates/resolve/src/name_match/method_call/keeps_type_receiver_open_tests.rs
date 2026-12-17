// codechi:test zut
//! Owner-kind gate for outside-looking type receivers.

use super::keeps_type_receiver_open::keeps_type_receiver_open;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:25214-25220, 15367-15370.
#[test]
fn zut_rust_owner_kinds_keep_type_receiver_open() {
    for kind in [
        NodeKind::Class, NodeKind::Struct, NodeKind::Union, NodeKind::Interface,
        NodeKind::Enum, NodeKind::Namespace, NodeKind::Module, NodeKind::Trait, NodeKind::TypeAlias,
    ] {
        assert!(keeps_type_receiver_open(kind, Language::Rust), "{kind:?}");
    }
}

// Fork name-matcher.ts:25214-25220, 15367-15370.
#[test]
fn zut_rust_other_kinds_do_not_keep_type_receiver_open() {
    for kind in [
        NodeKind::File, NodeKind::EnumMember, NodeKind::Function, NodeKind::Method,
        NodeKind::Variable, NodeKind::Constant, NodeKind::Field, NodeKind::Property,
        NodeKind::Protocol, NodeKind::Parameter, NodeKind::Import, NodeKind::Export,
        NodeKind::Route, NodeKind::Component,
    ] {
        assert!(!keeps_type_receiver_open(kind, Language::Rust), "{kind:?}");
    }
}

// Fork name-matcher.ts:25214-25220, 15367-15370.
#[test]
fn zut_csharp_only_owner_kinds_keep_type_receiver_open() {
    for (kind, expected) in [
        (NodeKind::Class, true), (NodeKind::Struct, true), (NodeKind::Union, true),
        (NodeKind::Interface, true), (NodeKind::Enum, true), (NodeKind::Namespace, true),
        (NodeKind::Module, true), (NodeKind::Trait, true), (NodeKind::TypeAlias, true),
        (NodeKind::EnumMember, false), (NodeKind::Function, false), (NodeKind::Method, false),
        (NodeKind::Variable, false), (NodeKind::Constant, false), (NodeKind::Protocol, false),
    ] {
        assert_eq!(keeps_type_receiver_open(kind, Language::Csharp), expected, "{kind:?}");
    }
}

// Fork name-matcher.ts:25214-25220, 15367-15370.
#[test]
fn zut_java_only_owner_kinds_keep_type_receiver_open() {
    for (kind, expected) in [
        (NodeKind::Class, true), (NodeKind::Struct, true), (NodeKind::Union, true),
        (NodeKind::Interface, true), (NodeKind::Enum, true), (NodeKind::Namespace, true),
        (NodeKind::Module, true), (NodeKind::Trait, true), (NodeKind::TypeAlias, true),
        (NodeKind::EnumMember, false), (NodeKind::Function, false), (NodeKind::Method, false),
        (NodeKind::Variable, false), (NodeKind::Constant, false), (NodeKind::Protocol, false),
    ] {
        assert_eq!(keeps_type_receiver_open(kind, Language::Java), expected, "{kind:?}");
    }
}

// Fork name-matcher.ts:25214-25220.
#[test]
fn zut_swift_non_owner_kinds_keep_type_receiver_open() {
    for kind in [NodeKind::EnumMember, NodeKind::Function] {
        assert!(keeps_type_receiver_open(kind, Language::Swift), "{kind:?}");
    }
}
