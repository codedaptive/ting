//! `is_form_path`: whether the fork routes a Pascal file to its form extractor (`tree-sitter.ts:10182`,
//! `:10228-10232`).

/// Whether `file_path`'s Node `path.extname`, lowercased, is `.dfm` or `.fmx`. As in `extname`, trailing `/` go
/// first, the extension starts at the last `.` of the last segment, and a segment's leading `.` starts none
/// (`.dfm` has no extension).
pub fn is_form_path(file_path: &str) -> bool {
    let name = file_path.trim_end_matches('/').rsplit('/').next().unwrap_or_default();
    match name.rfind('.') {
        Some(dot) if dot > 0 => matches!(name[dot..].to_lowercase().as_str(), ".dfm" | ".fmx"),
        _ => false,
    }
}
