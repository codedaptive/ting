use crate::python::class_members::python_bases;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Node, NodeKind};
use std::collections::BTreeSet;

pub(crate) fn class_member_names(ctx: &dyn ResolutionContext, class: &Node) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut pending = vec![class.clone()];
    while let Some(owner) = pending.pop() {
        if !seen.insert(owner.id.clone()) {
            continue;
        }
        let prefix = format!("{}::", owner.qualified_name);
        for node in ctx.shared_nodes_in_file(&owner.file_path).iter() {
            let Some(member) = node.qualified_name.strip_prefix(&prefix) else {
                continue;
            };
            if !member.is_empty()
                && !member.contains("::")
                && matches!(
                    node.kind,
                    NodeKind::Method
                        | NodeKind::Function
                        | NodeKind::Property
                        | NodeKind::Field
                        | NodeKind::Variable
                        | NodeKind::Constant
                        | NodeKind::EnumMember
                )
            {
                names.insert(member.to_owned());
            }
        }
        pending.extend(python_bases(&owner, ctx));
    }
    names
}
