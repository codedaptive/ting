//! `resolve_object_literal_binding`: `container.member` through the binding an object literal's property names (fork
//! name-matcher.ts:15571).

use crate::has_parameter_binding::has_parameter_binding;
use crate::js_block_index::JsBlockIndex;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::driver::ImportStrategy;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::object_literal::line_at;
use ::resolve_base::object_literal::object_literal_property;
use ::resolve_base::object_literal::range_within;
use ::resolve_base::source_text::rust_byte_column;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Node, NodeKind, ReferenceKind};
use ::strip_comments::strip_comments::{blank_string_contents, strip_comments_for_regex, CommentLang};

/// The confidence and strategy of a member reached through its binding (fork name-matcher.ts:15618, :15624).
const CONFIDENCE: f64 = 0.85;

/// The offsets of the `{` of every block open at a node's start in `code`, outermost first (the fork's `scopeAt`,
/// name-matcher.ts:15591-15599). Columns are read as UTF-16 units on the node's line.
fn scope_at(n: &Node, lines: &[String], index: &JsBlockIndex) -> Vec<usize> {
    let mut scope = Vec::new();
    let mut at = index.offset(
        usize::try_from(n.start_line).unwrap_or(usize::MAX),
        rust_byte_column(line_at(lines, n.start_line), n.start_column),
    );
    while let Some((open, _)) = index.block_at(at) {
        scope.push(open);
        at = open;
    }
    scope.reverse();
    scope
}

/// `container.member` where the member's property names a binding, `{ getUser }` or `{ getUser: fetchUser }` (fork
/// `resolveObjectLiteralBinding`, name-matcher.ts:15571-15627): that binding where the literal is written. `None`
/// when a function or method around the container takes the binding as a parameter (its signature read as
/// `hasParameterBinding` reads it). Otherwise the nearest of the container's file's functions, classes, constants,
/// variables and components named the binding whose blocks hold the container: it is the answer when the reference
/// accepts it (a call takes a function, method or class; another reference also a constant, variable or component),
/// and none when it does not, as a nearer value shadows an outer function. With no such local, the binding through
/// the container file's imports (`ImportStrategy::resolve_via_import`, the fork's `resolveImport`, asked from the
/// container's position), when the reference accepts what it reaches. Both answer at 0.85, instance-method.
pub fn resolve_object_literal_binding(
    container: &Node,
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let binding = object_literal_property(container, member, ctx).flatten().and_then(|(binding, _)| binding)?;
    let in_file = ctx.get_nodes_in_file(&container.file_path);
    let shadowed = in_file.iter().any(|n| {
        matches!(n.kind, NodeKind::Function | NodeKind::Method)
            && range_within(container, n)
            && n.signature.as_deref().is_some_and(|s| has_parameter_binding(&format!("{s} {{"), &binding))
    });
    if shadowed {
        return None;
    }
    let lines = ctx.read_lines(&container.file_path)?;
    let index = JsBlockIndex::read(&blank_string_contents(
        &strip_comments_for_regex(&lines.join("\n"), CommentLang::TypeScript),
        None,
    ));
    let scope = scope_at(container, &lines, &index);
    let is_call = r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls);
    let accepts = |n: &Node| match n.kind {
        NodeKind::Function | NodeKind::Method | NodeKind::Class => true,
        NodeKind::Constant | NodeKind::Variable | NodeKind::Component => !is_call,
        _ => false,
    };
    let mut nearest: Option<(usize, &Node)> = None;
    for n in in_file.iter().filter(|n| {
        n.name == binding
            && n.id != container.id
            && matches!(
                n.kind,
                NodeKind::Function | NodeKind::Class | NodeKind::Constant | NodeKind::Variable | NodeKind::Component
            )
    }) {
        let own = scope_at(n, &lines, &index);
        if scope.starts_with(&own) && nearest.is_none_or(|(depth, _)| own.len() > depth) {
            nearest = Some((own.len(), n));
        }
    }
    if let Some((_, local)) = nearest {
        return accepts(local).then(|| ResolvedRef::new(r, &local.id, CONFIDENCE, ResolvedBy::InstanceMethod));
    }
    let mut at = r.clone();
    (at.file_path, at.language, at.from_node_id) = (container.file_path.clone(), container.language, container.id.clone());
    (at.line, at.column, at.reference_name) = (container.start_line, container.start_column, binding);
    let target = ImportStrategy::resolve_via_import(imports, &at, ctx)
        .and_then(|imported| ctx.get_node_by_id(&imported.target_node_id))
        .filter(accepts)?;
    Some(ResolvedRef::new(r, &target.id, CONFIDENCE, ResolvedBy::InstanceMethod))
}
