//! `RouteWalk::visit`: one route object of a routes table (fork frameworks/vue-router.ts:144-182).

use crate::component_of::component_of;
use crate::field_string::field_string;
use crate::route_walk::RouteWalk;
use crate::vue_layout::VueLayout;
use crate::vue_route_entry::VueRouteEntry;
use resolve_framework_object_literal::read_fields;
use std::ops::Range;

/// :161: how deep `children` are followed.
const MAX_DEPTH: u32 = 12;

impl RouteWalk<'_> {
    /// Reads the object whose braces are at `obj`, under the parent path `prefix` (`None` at the top level) and
    /// inside `layouts`. Nothing is read from an object with no `path` string or whose path is relative at the top
    /// level (`*`). Otherwise its children are walked first, then the route itself is emitted unless: it names no
    /// component, or it has children and either a child claims its address or it redirects (a layout, not a screen).
    pub(crate) fn visit(&mut self, obj: Range<usize>, prefix: Option<&str>, layouts: &[VueLayout], depth: u32) {
        let safe = self.safe;
        let fields = read_fields(safe, obj.start, obj.end);
        let Some(path_field) = fields.get("path") else {
            return;
        };
        let Some(path) = field_string(path_field.text).and_then(|own| full_path(own, prefix)) else {
            return;
        };
        let component = fields
            .get("component")
            .or_else(|| fields.get("components"))
            .and_then(|field| component_of(field.text));
        let children = fields.get("children");
        let child_claims_address = match children {
            Some(children) if depth < MAX_DEPTH => {
                let inner: Vec<VueLayout> = layouts.iter().cloned().chain(component.clone()).collect();
                self.visit_children(children.at, &path, &inner, depth)
            }
            _ => false,
        };
        let Some(component) = component else {
            return;
        };
        if children.is_some() && (child_claims_address || fields.contains_key("redirect")) {
            return;
        }
        let name = fields.get("name").and_then(|field| field_string(field.text));
        if !self.seen.insert(format!("{path} {}", name.as_deref().unwrap_or_default())) {
            return;
        }
        let newlines = safe[..path_field.at].bytes().filter(|b| *b == b'\n').count();
        self.out.push(VueRouteEntry {
            path,
            name,
            component: Some(component.component),
            spec: component.spec,
            layouts: layouts.to_vec(),
            line: u32::try_from(newlines).unwrap_or(u32::MAX).saturating_add(1),
        });
    }
}

/// :150-154: an absolute path as written; a relative one joined onto its parent's (an empty one is the parent's
/// own), or `None` at the top level. Trailing slashes are dropped from any path but `/`.
fn full_path(own: String, prefix: Option<&str>) -> Option<String> {
    let path = if own.starts_with('/') {
        own
    } else if own.is_empty() {
        prefix?.to_string()
    } else {
        let prefix = prefix?;
        format!("{}/{own}", if prefix == "/" { "" } else { prefix })
    };
    Some(if path.len() > 1 { path.trim_end_matches('/').to_string() } else { path })
}
