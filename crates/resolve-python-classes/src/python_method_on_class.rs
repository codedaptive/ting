//! A method on a Python class, or on a base it names, as a resolution.

use std::collections::BTreeSet;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::Node;

use crate::python_find_method::python_find_method;

/// `method` on `cls` or a base its `class` line names (`python_find_method`) as `r`'s instance-method resolution
/// (fork `pythonMethodOnClass`, name-matcher.ts:28502-28512): 0.85 for the class's own method, 0.8 for an inherited
/// one. The files read on the way are added to `read`.
pub fn python_method_on_class(
    cls: &Node,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    read: &mut BTreeSet<String>,
) -> Option<ResolvedRef> {
    let (target, inherited) = python_find_method(cls, method, ctx, read)?;
    Some(ResolvedRef::new(r, &target.id, if inherited { 0.8 } else { 0.85 }, ResolvedBy::InstanceMethod))
}
