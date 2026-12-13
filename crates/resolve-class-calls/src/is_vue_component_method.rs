//! `is_vue_component_method`: is a method one a Vue Options API component declares for itself?

use shared_model::Node;
use shared_model::NodeKind;

/// Whether `n` is a method of a `.vue` file whose qualified name is the file's base name and its own
/// (`index::handleLogin` in `index.vue`; fork `isVueComponentMethod`, name-matcher.ts:25612-25615). Such a method is
/// reached as `this.m()` inside its component, never as `form.handleLogin()` on some other value, so a by-name guess
/// takes it only for a `this` call in its own file (`method_name_candidates`).
pub fn is_vue_component_method(n: &Node) -> bool {
    let Some(stem) = n.file_path.strip_suffix(".vue") else {
        return false;
    };
    let base = stem.rsplit('/').next().unwrap_or(stem);
    n.kind == NodeKind::Method && n.qualified_name == format!("{base}::{}", n.name)
}
