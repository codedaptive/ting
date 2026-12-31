// codechi:test rit
//! Written type-name positions from fork 4fdda779: __tests__/c-cpp-member-type-refs.test.ts:280-284.

use super::c_member_type_names::c_member_type_names;
use super::sibling_test_support::with_syntax;
use crate::tree_sitter::test_support::{with_context, Config};
use ::shared::{EdgeKind, ReferenceKind};
use crate::tree_sitter::WalkSource;

#[test]
fn u1_review_sibling_push_c_type_refs_uses_owner_and_written_name_positions() {
    let source = "struct a {\n  const struct b *x;\n  std::vector<ns::c> y;\n};\n";
    with_syntax("cpp", source, |root| {
        assert!(!root.has_error());
        with_context(source, &Config::default(), |ctx, _| {
            ctx.push_c_type_refs(
                c_member_type_names(root.named_child(0).unwrap(), "a", &WalkSource::utf8(source)),
                "holder-id",
            );
            let refs: Vec<_> = ctx.result.unresolved_references.iter()
                .map(|r| (
                    r.from_node_id.as_str(), r.reference_name.as_str(),
                    r.line, r.column, r.reference_kind,
                ))
                .collect();
            assert_eq!(refs, [
                ("holder-id", "b", 2, 15, ReferenceKind::Edge(EdgeKind::References)),
                ("holder-id", "ns::c", 3, 14, ReferenceKind::Edge(EdgeKind::References)),
            ]);
        });
    });
}
