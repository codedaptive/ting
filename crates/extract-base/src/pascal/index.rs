use crate::pascal::strip_angle_groups;
use ::shared_model::NodeKind;
use crate::context::NativeWalker;
use std::collections::{HashMap, HashSet};

/// The index, built from the nodes so far at its first use: each method's and function's lowercased name (the
/// first node to take it keeps it), and each method's qualified name from every scope on, dotted and lowercased
/// (`Unit::TFoo::Bar` gives `unit.tfoo.bar` and `tfoo.bar`; a later method with the same key takes it).
pub(crate) fn pascal_method_index<'c>(ctx: &'c mut NativeWalker<'_>) -> &'c mut HashMap<String, String> {
    let nodes = &ctx.state.result.nodes;
    ctx.pascal.method_index.get_or_insert_with(|| {
        let mut index = HashMap::new();
        for n in nodes
            .iter()
            .filter(|n| matches!(n.kind, NodeKind::Method | NodeKind::Function))
        {
            index.entry(n.name.to_lowercase()).or_insert_with(|| n.id.clone());
            let parts: Vec<&str> = n.qualified_name.split("::").collect();
            if n.kind == NodeKind::Method && parts.len() >= 2 {
                for i in 0..parts.len() - 1 {
                    index.insert(parts[i..].join(".").to_lowercase(), n.id.clone());
                }
            }
        }
        index
    })
}

/// For a routine of class `class_qn` (`None` or empty: none), lowercased: every enum member's name (visible
/// unqualified), the class's own fields, properties, constants and variables (qualified directly under it, generic
/// arguments left out), and the unit's (no `::` in the qualified name). Built from the nodes so far at the first
/// ask for the class and kept for the file.
pub(crate) fn pascal_data_names<'c>(ctx: &'c mut NativeWalker<'_>, class_qn: Option<&str>) -> &'c HashSet<String> {
    let class_qn = class_qn.filter(|qn| !qn.is_empty());
    let nodes = &ctx.state.result.nodes;
    ctx.pascal
        .data_name_sets
        .entry(class_qn.unwrap_or("").to_string())
        .or_insert_with(|| {
            let prefix = class_qn.map(|qn| format!("{}::", qn.to_lowercase()));
            let mut names = HashSet::new();
            for n in nodes {
                if n.kind == NodeKind::EnumMember {
                    names.insert(n.name.to_lowercase());
                    continue;
                }
                if !matches!(
                    n.kind,
                    NodeKind::Field | NodeKind::Property | NodeKind::Constant | NodeKind::Variable
                ) {
                    continue;
                }
                let qn = strip_angle_groups(&n.qualified_name).to_lowercase();
                let own = prefix
                    .as_ref()
                    .is_some_and(|p| qn.strip_prefix(p.as_str()).is_some_and(|rest| !rest.contains("::")));
                if own || !qn.contains("::") {
                    names.insert(n.name.to_lowercase());
                }
            }
            names
        })
}
