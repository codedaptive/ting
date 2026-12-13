//! `module_tail`: the tail of a reference that waits for a module (CodeGraph's `moduleTail`).

use super::path_stem::path_stem;

/// What a module reference's tail starts with. No symbol's name does, so a lookup by symbol names never finds one.
const MODULE_KEY: &str = "module:";

/// The tail of a reference that waits for a module rather than for a name: `module:` and the module path's stem.
/// `./pages/Team` gives `module:Team`, `@/views/error/404.vue` gives `module:404`. When the path's last segment is
/// only dots it is the empty string.
pub fn module_tail(module_path: &str) -> String {
    let stem = path_stem(module_path);
    if stem.is_empty() {
        String::new()
    } else {
        format!("{MODULE_KEY}{stem}")
    }
}
