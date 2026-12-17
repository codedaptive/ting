//! `format_files_flat`: `files` as a flat list.

use ::shared_text::locale_compare;
use ::shared_model::FileRecord;

/// The fork's `formatFilesFlat`: a count heading, then one line per file by path using shared `locale_compare`,
/// with its language and symbol count unless `include_metadata` is off.
pub fn format_files_flat(files: &[&FileRecord], include_metadata: bool) -> String {
    let mut sorted = files.to_vec();
    sorted.sort_by(|a, b| locale_compare(&a.path, &b.path));
    let mut lines = vec![format!("**Files ({})**", files.len()), String::new()];
    for file in sorted {
        lines.push(if include_metadata {
            format!(
                "- {} ({}, {} symbols)",
                file.path,
                file.language.as_str(),
                file.node_count
            )
        } else {
            format!("- {}", file.path)
        });
    }
    lines.join("\n")
}
