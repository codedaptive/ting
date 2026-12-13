//! `is_browser_host_global`: whether a JS/TS name is one of the browser's own objects where it is written (fork
//! `name-matcher.ts:4369-4372`).

use resolve_call_syntax::is_js_family;
use crate::uses_name_only_as_receiver::uses_name_only_as_receiver;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// The fork's `JS_BROWSER_HOST_GLOBALS` (`js-builtins.ts:17-20`): the global object under its names and the members
/// of it that code calls straight on.
const JS_BROWSER_HOST_GLOBALS: [&str; 11] = [
    "window",
    "self",
    "globalThis",
    "document",
    "localStorage",
    "sessionStorage",
    "location",
    "history",
    "navigator",
    "screen",
    "performance",
];

/// Whether `name` is a browser host object in the reference's file: the reference is JS-family, the name is one of
/// `JS_BROWSER_HOST_GLOBALS`, and the file uses it only as a receiver. A file that binds or imports the name
/// (`var self = this`, `const history = createRouter()`) calls what that holds instead.
pub fn is_browser_host_global(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    is_js_family(r.language)
        && JS_BROWSER_HOST_GLOBALS.contains(&name)
        && uses_name_only_as_receiver(name, &r.file_path, ctx)
}
