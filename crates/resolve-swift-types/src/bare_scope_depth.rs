//! `SwiftTypes::bare_scope_depth`: how deep code sits in the scope of a type it names bare.

use resolve_swift_paths::parent_path;
use crate::swift_types::SwiftTypes;
use shared_model::Node;

/// Whether `scope` is `path` or inside it, with `path` taken whole or as any tail of its segments (an
/// `extension API.PackageController` carries only its last segment, `PackageController::get`).
fn inside(scope: &str, path: &str) -> bool {
    let segs: Vec<&str> = path.split("::").collect();
    (0..segs.len()).any(|i| {
        let suffix = segs[i..].join("::");
        scope == suffix || scope.starts_with(&format!("{suffix}::"))
    })
}

impl SwiftTypes<'_> {
    /// How deep the code at `from` sits in `target`'s scope, when it may name `target` bare: 0 for a top-level type, the
    /// parent's segment count inside the parent or a subtype of it, one more inside the type itself; `None` when out of
    /// scope.
    pub fn bare_scope_depth(&self, target: &Node, from: Option<&Node>) -> Option<usize> {
        let Some(parent) = parent_path(target) else {
            return Some(0);
        };
        let scope = &from?.qualified_name;
        let depth = parent.split("::").count();
        // Inside the type itself (`extension NIOBSDSocket.Option { static let x: Option }`) or inside its parent.
        if inside(scope, &target.qualified_name) {
            return Some(depth + 1);
        }
        if inside(scope, parent) {
            return Some(depth);
        }
        // A subclass (or conformer) names its supertype's nested types bare.
        let parent_name = parent.rsplit("::").next().unwrap_or(parent);
        scope
            .split("::")
            .any(|name| self.inherited_type_names(name).contains(parent_name))
            .then_some(depth)
    }
}
