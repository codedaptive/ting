use extract_base_context::Walker as _;
use crate::pascal::{
    extract_pascal_free_routine, pascal_method_index, named_child_of_kind, strip_angle_groups, truncate_at_angle,
    visit_pascal_block, walk_pascal_routine,
};
use ::shared_model::{EdgeKind, NodeKind};
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra, PascalScope};
use crate::syntax::is_js_whitespace;

/// Each `moduleName` of the clause is an import node whose signature is the whole clause, trimmed as JavaScript
/// trims, and an imports reference from the current scope at the unit's name.
pub(crate) fn extract_pascal_uses(ctx: &mut NativeWalker, node: Node) {
    let clause = ctx.walk_source().node_text(node).trim_matches(is_js_whitespace);
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        if child.kind() != "moduleName" {
            continue;
        }
        let unit = ctx.walk_source().node_text(child);
        let extra = NodeExtra {
            signature: Some(clause.to_string()),
            ..NodeExtra::default()
        };
        ctx.create_node(NodeKind::Import, unit, child, extra);
        ctx.add_ref(unit.to_string(), EdgeKind::Imports, child);
    }
}

/// The module takes its `moduleName`, or the file's name without its extension when that is empty. Its sections
/// are visited with the file, not the module, as their parent.
pub(crate) fn extract_pascal_module(ctx: &mut NativeWalker, node: Node) {
    let written = named_child_of_kind(node, "moduleName").map_or("", |name| ctx.walk_source().node_text(name));
    let name = if written.is_empty() {
        file_stem(ctx.file_path)
    } else {
        written
    };
    ctx.create_node(NodeKind::Module, name, node, NodeExtra::default());
    ctx.visit_named_children(node);
}

/// `path.basename(filePath).replace(/\.[^.]+$/, '')`: the last path segment less its last `.` and what follows it,
/// when something follows it.
fn file_stem(path: &str) -> &str {
    let base = path.rsplit('/').next().unwrap_or(path);
    match base.rfind('.') {
        Some(dot) if dot + 1 < base.len() => &base[..dot],
        _ => base,
    }
}

/// Outside a routine (a program's main block, `initialization`, `finalization`) the names in the block are the
/// unit's: the walk opens a scope that declares only `Result` for it. A `blockTr` may also hold declarations,
/// which are visited as declarations.
pub(crate) fn visit_pascal_outer_block(ctx: &mut NativeWalker, node: Node) {
    let outside = ctx.pascal.scopes.is_empty();
    if outside {
        ctx.pascal.scopes.push(PascalScope {
            locals: [("result".to_string(), None)].into(),
            ..PascalScope::default()
        });
    }
    visit_pascal_block(ctx, node, node.kind() == "blockTr");
    if outside {
        ctx.pascal.scopes.pop();
    }
}

/// The implementation's calls belong to the routine it implements: the method or function whose dotted name or
/// bare name matches (case-insensitive), else, for a free routine (no `.` in its name) that nothing declares, a
/// function node made from its header, else the current scope. A method's class (`TList<T>.Add` belongs to
/// `TList`) rides along for the names its body reads.
pub(crate) fn extract_pascal_def_proc(ctx: &mut NativeWalker, node: Node) {
    let Some(header) = named_child_of_kind(node, "declProc") else {
        return;
    };
    let Some(name) = header.child_by_field_name("name") else {
        return;
    };
    let full_name = ctx.walk_source().node_text(name).trim_matches(is_js_whitespace).to_string();
    let short_name = full_name.rsplit('.').next().unwrap_or(&full_name);
    let full_key = full_name.to_lowercase();
    let short_key = short_name.to_lowercase();
    let index = pascal_method_index(ctx);
    let mut routine_id = index.get(&full_key).or_else(|| index.get(&short_key)).cloned();
    let dotted = full_name.contains('.');
    if routine_id.is_none() && !dotted {
        routine_id = extract_pascal_free_routine(ctx, header, &full_name, full_key, short_key.clone());
    }
    let Some(routine_id) = routine_id.or_else(|| ctx.node_stack.last().cloned()) else {
        return;
    };
    let written = strip_angle_groups(&full_name);
    let owner = dotted.then(|| written.rsplit_once('.').map_or("", |(owner, _)| owner).replace('.', "::"));
    let id = routine_id.clone();
    // What a routine nested in this one is qualified under: the routine's node, or its name as written when
    // the implementation matched none.
    let qualified_name = move |ctx: &NativeWalker| match ctx.result.nodes.iter().find(|n| n.id == id) {
        Some(routine) if routine.kind != NodeKind::File => routine.qualified_name.clone(),
        _ => written.replace('.', "::"),
    };
    let routine = truncate_at_angle(&short_key).to_string();
    walk_pascal_routine(ctx, node, routine_id, owner, routine, &qualified_name);
}
