// codechi:test zit
//! Recovery U2, joins: the ExtractorContext entry points whose current signatures a hook can call from begin_file. A join
//! whose signature changes in the recovery is not referenced here; it is recorded as a phase2 compile obligation.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named};
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::NodeExtra;
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

struct JoinProbe;

impl LanguageHooks for JoinProbe {
    fn begin_file(&self, root: Node, ctx: &mut ExtractorContext) {
        let index = ctx.create_node(NodeKind::Constant, "first", root, NodeExtra::default());
        if index == Some(ctx.result.nodes.len() - 1) {
            ctx.create_node(NodeKind::Constant, "indexed", root, NodeExtra::default());
        }
        if let Some(child) = root.named_child(0) {
            ctx.extract_structure(child, NodeKind::Struct);
        }
    }
}

// Expected: create_node returns the index of the node it stored, which is that node's position in the result.
#[test]
fn recovery_u2_join_create_node_returns_the_index_of_the_node_it_stored() {
    let mut native = Native::new("rust", Language::Rust);
    native.hooks = Box::new(JoinProbe);
    let result = extract_checked("src/test.rs", "fn f() {}", &native);
    assert_eq!(kinds_named(&result, "indexed"), [NodeKind::Constant]);
}

// Expected: extract_structure called with a node and a kind mints that kind from the node's name field.
#[test]
fn recovery_u2_join_extract_structure_mints_the_kind_it_is_given() {
    let mut native = Native::new("rust", Language::Rust);
    native.hooks = Box::new(JoinProbe);
    let result = extract_checked("src/test.rs", "struct S {}", &native);
    assert_eq!(kinds_named(&result, "S"), [NodeKind::Struct]);
}
