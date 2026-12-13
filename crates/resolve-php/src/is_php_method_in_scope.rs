//! `is_php_method_in_scope`: whether a `$this`/`self`/`parent` PHP call can mean a given method.

use crate::is_php_type_kind::is_php_type_kind;
use crate::php_ancestry::php_ancestry;
use crate::php_self_via::PhpSelfVia;
use crate::php_supertype_qns::php_supertype_qns;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Node, NodeKind};

/// Whether `method` can be what PHP call `r`, written through `via`, means (fork `isPhpMethodInScope`,
/// `name-matcher.ts:9192-9224`). True for a method with no `::` owner, or when no PHP type in `r`'s file holds its
/// line (the latest-starting one is the enclosing type), or that type is a trait (inside a trait `$this` is whichever
/// class uses it). Otherwise the owner must be in the ancestry of the enclosing type (of its supertypes for
/// `parent::`); or, for a self call, the owner descends from the enclosing type (BookStack's `Entity` calls a `Page`
/// method), or the ancestry left the repository and the owner is a trait (the outside parent's members are unseen,
/// the repository's traits among them). Drupal's `$this->assertEquals()` is PHPUnit's, not a comparator's.
pub fn is_php_method_in_scope(
    method: &Node,
    r: &UnresolvedRef,
    via: PhpSelfVia,
    ctx: &dyn ResolutionContext,
) -> bool {
    let Some(cut) = method.qualified_name.rfind("::") else {
        return true;
    };
    let owner = method.qualified_name[..cut].to_string();
    let mut enclosing: Option<Node> = None;
    for n in ctx.get_nodes_in_file(&r.file_path) {
        if is_php_type_kind(n.kind)
            && n.start_line <= r.line
            && n.end_line >= r.line
            && enclosing.as_ref().is_none_or(|e| n.start_line > e.start_line)
        {
            enclosing = Some(n);
        }
    }
    let Some(enclosing) = enclosing.filter(|e| e.kind != NodeKind::Trait) else {
        return true;
    };
    let start = match via {
        PhpSelfVia::Parent => php_supertype_qns(&enclosing, ctx),
        PhpSelfVia::SelfOwn => vec![enclosing.qualified_name.clone()],
    };
    let up = php_ancestry(&start, ctx);
    if up.qns.contains(&owner) {
        return true;
    }
    if via != PhpSelfVia::SelfOwn {
        return false;
    }
    php_ancestry(std::slice::from_ref(&owner), ctx).qns.contains(&enclosing.qualified_name)
        || (up.leaves_repo
            && ctx.get_nodes_by_qualified_name(&owner).iter().any(|d| d.kind == NodeKind::Trait))
}
