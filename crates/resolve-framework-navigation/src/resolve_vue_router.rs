//! `resolve_vue_router`: a Vue Router reference resolved (fork frameworks/vue-router.ts:330-333,481-499).

use crate::resolve_vue_navigation::resolve_vue_navigation;
use resolve_framework_vue_router::route_component;
use crate::vue_router_framework::VueRouterFramework;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::serde_json::{Map, Value};
use ::shared_model::{EdgeKind, ReferenceKind};

/// A route's own references first: a `references` ref `layout:<…>` binds to the layout component, with metadata
/// `{layout: true}`; a `calls` ref binds to the component the route renders, so a `.vue` `Login` view wins over a
/// `login` store action of the same name. Both at confidence 0.95. Any other `calls` ref is read as a navigation
/// call; any other ref is `None`.
pub(crate) fn resolve_vue_router(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    framework: &VueRouterFramework,
) -> Option<ResolvedRef> {
    let route_ref = r.from_node_id.starts_with("route:") && r.from_node_id.ends_with(":vue");
    match r.reference_kind {
        ReferenceKind::Edge(EdgeKind::References) if route_ref => {
            let layout = route_component(r.reference_name.strip_prefix("layout:")?, &r.file_path, ctx)?;
            Some(ResolvedRef {
                metadata: Some(Map::from_iter([("layout".to_string(), Value::Bool(true))])),
                ..ResolvedRef::new(r, &layout.id, 0.95, ResolvedBy::Framework)
            })
        }
        ReferenceKind::Edge(EdgeKind::Calls) if route_ref => {
            let component = route_component(&r.reference_name, &r.file_path, ctx)?;
            Some(ResolvedRef::new(r, &component.id, 0.95, ResolvedBy::Framework))
        }
        ReferenceKind::Edge(EdgeKind::Calls) => resolve_vue_navigation(r, ctx, framework),
        _ => None,
    }
}
