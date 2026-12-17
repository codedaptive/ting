// codechi:test rit
//! Member ownership and language guard from fork 4fdda779: __tests__/c-cpp-member-type-refs.test.ts and tree-sitter.ts extractCMemberTypeRefs.

use super::native_fixture::Native;
use super::sibling_test_support::with_syntax;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::test_support::{with_context, Config};
use ::shared::{EdgeKind, Language, ReferenceKind};

#[test]
fn u1_review_sibling_anonymous_member_type_references_holder() {
    let mut native = Native::bound("c", Language::C);
    native.structs = &["struct_specifier"];
    native.unions = &["union_specifier"];
    let result = extract_tree_sitter(
        "a.h",
        "struct holder { union { ev *inside; int n; }; };",
        &native,
    );
    let holder = result.nodes.iter().find(|n| n.name == "holder").unwrap();
    let refs: Vec<_> = result.unresolved_references.iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str()))
        .collect();
    assert_eq!(refs, [(holder.id.as_str(), "ev")]);
}

#[test]
fn u1_review_sibling_non_c_language_adds_no_member_type_refs() {
    let source = "struct holder { union { ev *inside; int n; }; };";
    with_syntax("c", source, |root| {
        assert!(!root.has_error());
        with_context(source, &Config::default(), |ctx, _| {
            // A C member-bearing node isolates the language guard from the syntax guard.
            ctx.extract_c_member_type_refs(root.named_child(0).unwrap(), 0);
            assert!(ctx.result.unresolved_references.is_empty());
        });
    });
}
