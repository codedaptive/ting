// codechi:test rit
use super::{
    pick_by_name_and_kind::pick_by_name_and_kind,
    test_support::{reference, target},
};
use ::resolve_base::context::MemoryContext;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
fn ranks_same_file_then_directory_then_preferred_folder_then_discovery() {
    let mut ctx = MemoryContext::default();
    for file in [
        "App/Lib/A.swift",
        "App/Models/A.swift",
        "App/A.swift",
        "App/Caller.swift",
    ] {
        ctx.add_node(target("Account", NodeKind::Struct, file));
    }
    let mut r = reference("Account");
    let pick = |r: &::resolve_base::types::UnresolvedRef| {
        pick_by_name_and_kind(r, &[NodeKind::Struct], &["/Models/"], &ctx)
    };
    assert_eq!(pick(&r), Some("App/Caller.swift:Account".into()));
    r.file_path = "App/Other.swift".into();
    assert_eq!(pick(&r), Some("App/A.swift:Account".into()));
    r.file_path = "Elsewhere/Caller.swift".into();
    assert_eq!(pick(&r), Some("App/Models/A.swift:Account".into()));
    assert_eq!(
        pick_by_name_and_kind(&r, &[NodeKind::Struct], &[], &ctx),
        Some("App/Lib/A.swift:Account".into())
    );
}

#[test]
fn inheritance_excludes_self_and_a_foreign_nested_type_is_not_a_bare_name() {
    let mut ctx = MemoryContext::default();
    let mut nested = target("Account", NodeKind::Struct, "App/Models/Nested.swift");
    nested.qualified_name = "Owner::Account".into();
    ctx.add_node(target("Owner", NodeKind::Class, "App/Models/Nested.swift"));
    ctx.add_node(nested);
    let own = target("Account", NodeKind::Struct, "App/Caller.swift");
    ctx.add_node(own.clone());
    let mut r = reference("Account");
    r.from_node_id = own.id;
    r.reference_kind = ReferenceKind::Edge(EdgeKind::Extends);
    assert_eq!(
        pick_by_name_and_kind(&r, &[NodeKind::Struct], &["/Models/"], &ctx),
        None
    );
    r.reference_kind = ReferenceKind::Edge(EdgeKind::References);
    assert!(pick_by_name_and_kind(&r, &[NodeKind::Struct], &[], &ctx).is_some());
}
