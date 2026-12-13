//! `other_supertype_named`: a unique namesake in place of a self-inheritance match.

use resolve_rank::owner_path_of;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::context::ResolutionContext;
use resolve_base_text::rust_byte_column;
use resolve_base_model::types::is_supertype_target;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

fn written_qualifier(
    r: &UnresolvedRef,
    name: &str,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let source = ctx.read_file(&r.file_path)?;
    let line = source
        .split('\n')
        .nth(usize::try_from(r.line).ok()?.checked_sub(1)?)?;
    cached_regex(&format!(
        r"^\s*((?:[A-Za-z0-9_$]+\.)+){}(?-u:\b)",
        regex::escape(name)
    ))?
    .captures(&line[rust_byte_column(line, r.column)..])?
    .get(1)?
    .as_str()
    .strip_suffix('.')
    .map(str::to_owned)
}

/// A preference narrows several candidates only when it leaves at least one.
fn prefer_if_many(candidates: &mut Vec<Node>, preferred: impl Fn(&Node) -> bool) {
    if candidates.len() > 1 && candidates.iter().any(&preferred) {
        candidates.retain(preferred);
    }
}

/// Require a unique eligible namesake after any written qualifier and same-file, then implements-kind preferences.
/// As in the fork, 0.8 marks this substitution as a qualified-name match while preserving the original reference.
pub(crate) fn other_supertype_named(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    // Left-to-right `::` pieces, then `.` within the last, as the fork's `split(/::|\./)` tokenizes `a:::b`.
    let name = r.reference_name.split("::").last()?.rsplit('.').next()?;
    let mut candidates: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| {
            n.id != r.from_node_id
                && is_supertype_target(n)
                && same_language_family(n.language, r.language)
        })
        .collect();
    if let Some(qualifier) = written_qualifier(r, name, ctx) {
        candidates.retain(|n| {
            let owner = owner_path_of(n, ctx);
            owner == qualifier || owner.ends_with(&format!(".{qualifier}"))
        });
    }
    prefer_if_many(&mut candidates, |n| n.file_path == r.file_path);
    if r.reference_kind == ReferenceKind::Edge(EdgeKind::Implements) {
        prefer_if_many(&mut candidates, |n| {
            matches!(n.kind, NodeKind::Protocol | NodeKind::Interface | NodeKind::Trait)
        });
    }
    match candidates.as_slice() {
        [only] => Some(ResolvedRef::new(r, &only.id, 0.8, ResolvedBy::QualifiedName)),
        _ => None,
    }
}
