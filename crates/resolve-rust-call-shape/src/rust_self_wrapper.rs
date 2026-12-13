//! `rust_self_wrapper`: explicit self types retain their wrapper for lookup.

use resolve_base_cache::owned_captures;
use shared_model::Node;

pub fn rust_self_wrapper(method: &Node) -> Option<String> {
    Some(owned_captures(r"^\(\s*(?:mut\s+)?self\s*:\s*(?:&\s*(?:'\w+\s+)?(?:mut\s+)?)?(?:(?:std|core|alloc)\s*::\s*\w+\s*::\s*)?(Pin|Box|Rc|Arc)\s*<", method.signature.as_deref()?)?[1].clone())
}
