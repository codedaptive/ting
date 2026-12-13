//! `node_relative`: Node's `path.relative` over the components of two absolute, lexically normalized paths.

use std::ffi::OsString;

/// A component's text as compared: lowercased on Windows, where Node's `path.win32.relative` lowercases both paths
/// before it compares them.
fn compare_key(component: &OsString, windows: bool) -> String {
    let text = component.to_string_lossy();
    if windows { text.to_lowercase() } else { text.into_owned() }
}

/// The whole path's text with `/` separators: a separator goes between two components unless one side already has
/// it (the root after a prefix, or a name after the root), so `["D:", "\\", "inc", "a"]` is `D:/inc/a`.
fn whole_path(components: &[OsString]) -> String {
    let mut text = String::new();
    for component in components {
        let component = component.to_string_lossy();
        if !text.is_empty() && !text.ends_with(['/', '\\']) && !component.starts_with(['/', '\\']) {
            text.push('/');
        }
        text.push_str(&component);
    }
    text.replace('\\', "/")
}

/// `to` relative to `from`, `/`-joined, as Node's `path.relative(from, to)` gives it once its `\` are turned to `/`.
/// Both are component texts of absolute, lexically normalized paths, root and prefix included (`["/", "a"]`, or
/// `["C:", "\\", "a"]` on Windows). Leading components compare exactly, or case folded when `windows`; the result is
/// one `..` per `from` component past the shared ones, then `to`'s remaining components in `to`'s own spelling, and
/// `""` when the two are equal. When `windows` and nothing is shared (another drive or UNC share), it is the whole
/// `to` path's text, which is absolute. Callers pass `cfg!(windows)`, the host rule the fork runs.
pub fn node_relative(from: &[OsString], to: &[OsString], windows: bool) -> String {
    let shared =
        from.iter().zip(to).take_while(|(f, t)| compare_key(f, windows) == compare_key(t, windows)).count();
    if windows && shared == 0 {
        return whole_path(to);
    }
    let ups = std::iter::repeat_n("..".to_string(), from.len() - shared);
    let downs = to[shared..].iter().map(|name| name.to_string_lossy().into_owned());
    ups.chain(downs).collect::<Vec<_>>().join("/")
}
