// codechi:test rit
use super::is_objc_declared_type_ref;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language, ReferenceKind};

#[test]
fn zut_objc_declared_type_ref_accepts_only_kind_prefixed_declaration_ids() {
    for (id, expected) in [
        ("struct:Holder.h:holder:2", true),
        ("union:Holder.h:holder:2", true),
        ("type_alias:Holder.h:holder:2", true),
        ("function:Holder.h:holder:2", false),
        ("class:Holder.h:holder:2", false),
        ("enum:Holder.h:holder:2", false),
        ("xstruct:Holder.h:holder:2", false),
        ("structural:Holder.h:holder:2", false),
        ("Holder.h:struct:holder:2", false),
    ] {
        let r = uref(id, "Widget", EdgeKind::References.into(), "Holder.h", Language::Objc, 2);
        assert_eq!(is_objc_declared_type_ref(&r), expected, "{id}");
    }
}

#[test]
fn zut_objc_declared_type_ref_requires_objc_and_references_edge() {
    for (language, kind, expected) in [
        (Language::Objc, ReferenceKind::Edge(EdgeKind::References), true),
        (Language::C, ReferenceKind::Edge(EdgeKind::References), false),
        (Language::Objc, ReferenceKind::Edge(EdgeKind::Calls), false),
        (Language::Objc, ReferenceKind::Edge(EdgeKind::Extends), false),
        (Language::Objc, ReferenceKind::FunctionRef, false),
    ] {
        let r = uref("struct:Holder.h:holder:2", "Widget", kind, "Holder.h", language, 2);
        assert_eq!(is_objc_declared_type_ref(&r), expected, "{language:?} {kind:?}");
    }
}
