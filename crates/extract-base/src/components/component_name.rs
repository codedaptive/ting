//! `component_name`: the component name each of the fork's markup extractors gives a file (`createComponentNode`).

/// The last segment of `file_path` split at `/` or `\` (the whole path when that segment is empty), without a
/// trailing `.<ext>` for the first of `extensions` it ends with: compared ASCII case-insensitively when
/// `ignore_case` (Razor's `/\.(razor|cshtml)$/i`), exactly otherwise (`/\.vue$/`, `/\.svelte$/`, `/\.astro$/`).
pub fn component_name(file_path: &str, extensions: &[&str], ignore_case: bool) -> String {
    let file_name = file_path.rsplit(['/', '\\']).next().filter(|s| !s.is_empty()).unwrap_or(file_path);
    for ext in extensions {
        let suffix_len = ext.len() + 1;
        let Some(at) = file_name.len().checked_sub(suffix_len) else { continue };
        let Some(suffix) = file_name.get(at..) else { continue };
        let ends = if ignore_case {
            suffix.eq_ignore_ascii_case(&format!(".{ext}"))
        } else {
            suffix == format!(".{ext}")
        };
        if ends {
            return file_name[..at].to_string();
        }
    }
    file_name.to_string()
}
