//! `alias_target`: the node a dotted name in a value's initializer reaches (4fdda779 const-alias-synthesizer.ts:192-228,
//! with `ownBinding` :174-178 and `memberOf` :180-190).

use resolve_import_scope::import_mappings_of;
use resolve_literal_holder::resolve_object_literal_binding;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_exports::is_stated_default_export;
use resolve_base_resolver::JsImportResolver;
use ::resolve_base_objects::resolve_object_literal_member;
use ::resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{EdgeKind, Node, NodeKind, ReferenceKind};

/// What a file's own top-level name can be, for a value to name it or a member of it (fork :44).
const BINDING_KINDS: [NodeKind; 5] =
    [NodeKind::Function, NodeKind::Component, NodeKind::Class, NodeKind::Constant, NodeKind::Variable];

/// The confidence the fork asks `resolveObjectLiteralMember` for (fork :187).
const MEMBER_CONFIDENCE: f64 = 0.9;

/// What `file` declares as `name` at its own top level: a node of a binding kind whose qualified name is the bare
/// name (fork `ownBinding`, :174-178).
fn own_binding(name: &str, file: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    ctx.shared_nodes_in_file(file)
        .iter()
        .find(|n| n.name == name && n.qualified_name == name && BINDING_KINDS.contains(&n.kind))
        .cloned()
}

/// The `member` of what `owner` is (fork `memberOf`, :180-190): for a class, its static method of that name in the
/// class's file; otherwise a member of the object literal `owner` holds, written there or only named
/// (`{ load, write: save }`), asked with `member` as the reference's name.
fn member_of(
    owner: &Node,
    member: &str,
    at: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Node> {
    if owner.kind == NodeKind::Class {
        return ctx
            .get_nodes_by_qualified_name(&format!("{}::{member}", owner.qualified_name))
            .into_iter()
            .find(|n| n.file_path == owner.file_path && n.kind == NodeKind::Method && n.is_static == Some(true));
    }
    let r = UnresolvedRef { reference_name: member.to_string(), ..at.clone() };
    let hit = resolve_object_literal_member(owner, member, &r, ctx, MEMBER_CONFIDENCE, ResolvedBy::Import)
        .or_else(|| resolve_object_literal_binding(owner, member, &r, ctx, imports))?;
    ctx.get_node_by_id(&hit.target_node_id)
}

/// The node the dotted `path` reaches from `alias` (fork `aliasTarget`, :192-228), through the file's imports and
/// then its own top level, never by the name alone. An import comes first: a CommonJS `const m = require('./m')` is
/// a const of the file and also the module. A namespace import alone (`ns`) reaches nothing, and `ns.f` is the
/// module's export `f`. A default import counts only where the module states it (`is_stated_default_export`):
/// elsewhere the resolver guesses at the first export, and an edge from here would present that guess as fact. Each
/// further name is a member of what the one before reached. The import is asked of `JsImportResolver`'s own
/// `resolve_via_import`, the fork's `resolveViaImport` (index.ts:878), not its `ImportStrategy` row, which tries a
/// Java or Kotlin import first.
pub(crate) fn alias_target(
    path: &str,
    alias: &Node,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<Node> {
    let at = UnresolvedRef {
        from_node_id: alias.id.clone(),
        reference_name: path.to_string(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: alias.start_line,
        column: alias.start_column,
        file_path: alias.file_path.clone(),
        language: alias.language,
        candidates: None,
        row_id: None,
        name_tail: None,
    };
    let mut names = path.split('.');
    let root = names.next()?;
    let mut members: Vec<&str> = names.collect();
    let binding =
        import_mappings_of(&alias.file_path, alias.language, ctx).into_iter().find(|m| m.local_name == root);
    let mut target = match binding {
        Some(binding) => {
            let reference_name = if binding.is_namespace {
                if members.is_empty() {
                    return None;
                }
                format!("{root}.{}", members.remove(0))
            } else {
                root.to_string()
            };
            let hit = imports.resolve_via_import(&UnresolvedRef { reference_name, ..at.clone() }, ctx)?;
            let target = ctx.get_node_by_id(&hit.target_node_id)?;
            if binding.is_default && !is_stated_default_export(&target, ctx) {
                return None;
            }
            target
        }
        None => own_binding(root, &alias.file_path, ctx)?,
    };
    for member in members {
        target = member_of(&target, member, &at, ctx, imports)?;
    }
    Some(target)
}
