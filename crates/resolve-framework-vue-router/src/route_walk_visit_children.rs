//! `RouteWalk::visit_children`: a route's `children` array (fork frameworks/vue-router.ts:159-173).

use crate::field_string::field_string;
use crate::route_walk::RouteWalk;
use crate::vue_layout::VueLayout;
use resolve_framework_object_literal::{match_bracket, read_fields, top_level_objects};

impl RouteWalk<'_> {
    /// Visits each object of the first `[…]` at or after the `children` key at byte `at`, under `path` and inside
    /// `layouts`. True when a child claims the parent's address: its own path is empty or the parent's full path.
    pub(crate) fn visit_children(&mut self, at: usize, path: &str, layouts: &[VueLayout], depth: u32) -> bool {
        let safe = self.safe;
        let Some(open) = safe.get(at..).and_then(|rest| rest.find('[')).map(|offset| at + offset) else {
            return false;
        };
        let Some(close) = match_bracket(safe, open) else {
            return false;
        };
        let mut claims = false;
        for child in top_level_objects(safe, open + 1, close) {
            let own = read_fields(safe, child.start, child.end).get("path").and_then(|field| field_string(field.text));
            if own.is_some_and(|own| own.is_empty() || own == path) {
                claims = true;
            }
            self.visit(child, Some(path), layouts, depth + 1);
        }
        claims
    }
}
