// codechi:test zit
use super::{test_support::*, ExtractorContext, LanguageHooks, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;
use std::cell::Cell;
use std::rc::Rc;

struct CountVisits(Rc<Cell<usize>>);

impl LanguageHooks for CountVisits {
    fn visit_node(&self, _node: Node, _ctx: &mut ExtractorContext) -> bool {
        self.0.set(self.0.get() + 1);
        false
    }
}

#[test]
fn cancelled_context_does_not_visit_or_add_declarations() {
    let calls = Rc::new(Cell::new(0));
    let config = Config {
        hooks: Box::new(CountVisits(Rc::clone(&calls))),
        ..Default::default()
    };
    with_context("fn first() {} fn second() {}", &config, |ctx, root| {
        ctx.cancel.set();
        ctx.visit_node(root);
        assert_eq!(ctx.result.nodes.len(), 1);
        assert_eq!(ctx.result.nodes[0].kind, NodeKind::File);
        assert_eq!(calls.get(), 0);
    });
}

struct Consume;
impl LanguageHooks for Consume {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        if node.kind() != "function_item" {
            return false;
        }
        ctx.create_node(NodeKind::Constant, "consumed", node, NodeExtra::default());
        true
    }
}
#[test]
fn consumed_declarations_never_run_default_extraction_or_visit_their_children() {
    let result = run(
        "fn outer() { fn inner() {} target(); }",
        &Config {
            hooks: Box::new(Consume),
            ..Default::default()
        },
    );
    assert_eq!(result.nodes.len(), 2);
    assert_eq!(result.nodes[1].name, "consumed");
    assert!(result.unresolved_references.is_empty());
}

use crate::tree_sitter::members_types::native_fixture;
use crate::tree_sitter::members_types::observe;
#[path = "declarations/recovery_u2_method_kinds.rs"]
mod recovery_u2_method_kinds;
#[path = "declarations/recovery_u2_dispatch.rs"]
mod recovery_u2_dispatch;
#[cfg(test)]
#[path = "declarations/recovery_u2_dispatch_sweep_cpp_constructors.rs"]
mod recovery_u2_dispatch_sweep_cpp_constructors;
#[cfg(test)]
#[path = "declarations/recovery_u2_dispatch_sweep_c_macros.rs"]
mod recovery_u2_dispatch_sweep_c_macros;
#[cfg(test)]
#[path = "declarations/recovery_u2_dispatch_sweep_declared_types.rs"]
mod recovery_u2_dispatch_sweep_declared_types;
#[cfg(test)]
#[path = "declarations/recovery_u2_dispatch_sweep_namespaces.rs"]
mod recovery_u2_dispatch_sweep_namespaces;
#[cfg(test)]
#[path = "declarations/recovery_u2_dispatch_sweep_callables.rs"]
mod recovery_u2_dispatch_sweep_callables;
#[cfg(test)]
#[path = "declarations/recovery_u2_dispatch_sweep_classifications.rs"]
mod recovery_u2_dispatch_sweep_classifications;
#[cfg(test)]
#[path = "declarations/recovery_u2_dispatch_sweep_swift_members.rs"]
mod recovery_u2_dispatch_sweep_swift_members;
#[cfg(test)]
#[path = "declarations/recovery_u2_dispatch_sweep_expressions.rs"]
mod recovery_u2_dispatch_sweep_expressions;
#[cfg(test)]
#[path = "declarations/recovery_u2_dispatch_sweep_member_gates.rs"]
mod recovery_u2_dispatch_sweep_member_gates;
