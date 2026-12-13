//! `scala_type_holder`: what holds a Scala type, as a chain link names it.

use crate::scala_package_clauses::scala_package_clauses;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

/// The simple name of what holds the Scala type `n` (fork `name-matcher.ts:7691-7695`): the segment of its qualified
/// name before its own, or, for a top-level type (Scala qualified names leave the package out), the last segment of
/// the last `package` clause in its file. "" when neither is there.
pub(crate) fn scala_type_holder(n: &Node, ctx: &dyn ResolutionContext) -> String {
    if let Some((outer, _)) = n.qualified_name.rsplit_once("::") {
        let outer = outer.rsplit("::").next().unwrap_or(outer);
        return outer.rsplit('.').next().unwrap_or(outer).to_owned();
    }
    let source = ctx.read_file(&n.file_path).unwrap_or_default();
    scala_package_clauses(&source)
        .last()
        .and_then(|clause| clause.rsplit('.').next())
        .unwrap_or_default()
        .to_owned()
}
