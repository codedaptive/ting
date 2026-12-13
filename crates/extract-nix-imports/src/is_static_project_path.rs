//! nix.ts:31-36 `isStaticProjectPath`: a relative path written out in full, never one built at evaluation time.

use ::source_model::js::{is_js_space, js_view};

/// The characters of nix.ts's `/[\s{}()[\];"'<>$]/` besides `\s`: braces, brackets, parentheses, quotes, angle
/// brackets, `;` and `$` mark a value that is not a plain path.
const NOT_IN_PATH: &[u8] = b"{}()[];\"'<>$";

/// Whether `value` starts with `./` or `../` and holds no JavaScript whitespace and none of `NOT_IN_PATH`.
pub(crate) fn is_static_project_path(value: &str) -> bool {
    (value.starts_with("./") || value.starts_with("../"))
        && !js_view(&value.encode_utf16().collect::<Vec<_>>()).iter().any(|&b| is_js_space(b) || NOT_IN_PATH.contains(&b))
}
