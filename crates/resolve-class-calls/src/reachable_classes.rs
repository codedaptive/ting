//! `reachable_classes`: the classes of a name a call may mean.

use resolve_receiver_words::is_method_owner_kind;
use ::resolve_base::context::ResolutionContext;
use resolve_rank::prefer_call_site_file;
use resolve_visibility::is_lexically_reachable;
use ::resolve_base::types::UnresolvedRef;
use ::shared::is_test_path;
use ::shared::Node;

/// The method owners named `name` that a call may mean, the call site's own file's first (#1079), in the fork's
/// class-strategy loop order: the reference's language only, lexically reachable from the call (a class a function
/// declares is named only in there), and never a test suite's class from production code.
pub fn reachable_classes(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Vec<Node> {
    let production = !is_test_path(&r.file_path);
    let owners: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(is_method_owner_kind)
        .collect();
    prefer_call_site_file(owners, &r.file_path)
        .into_iter()
        .filter(|c| c.language == r.language)
        .filter(|c| is_lexically_reachable(c, r, ctx))
        .filter(|c| !(production && is_test_path(&c.file_path)))
        .collect()
}
