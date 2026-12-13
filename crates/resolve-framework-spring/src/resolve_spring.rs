//! The Spring resolver's order of attempts (fork 4fdda779 src/resolution/frameworks/java.ts:61-212).

use crate::resolve_config_key::resolve_config_key;
use crate::resolve_config_key::resolve_config_prefix;
use crate::resolve_spring_convention::resolve_spring_convention;
use crate::route_handler_at::route_handler_at;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};

/// A route's handler method at 0.95; else, for a `{prefix}:prefix` reference, its config subtree's key and nothing
/// further; else a `@Value` config key; else the dependency-injection naming conventions.
pub(crate) fn resolve_spring(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    if let Some(handler) = route_handler_at(r, ctx) {
        return Some(ResolvedRef::new(r, &handler.id, 0.95, ResolvedBy::Framework));
    }
    if r.reference_name.ends_with(":prefix") {
        return resolve_config_prefix(r, ctx);
    }
    resolve_config_key(r, ctx).or_else(|| resolve_spring_convention(r, ctx))
}
