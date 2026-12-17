//! `format_files_grouped`: `files` grouped by language.

use ::shared_text::locale_compare;
use ::shared_model::FileRecord;

/// The fork's `formatFilesGrouped`: a total heading, then each language with its count, the language with most
/// files first (a tie keeps the order the languages were first met in `files`), its files by path as
/// shared `locale_compare` orders them, with their symbol count unless `include_metadata` is off, and a blank line after
/// each group (so the text ends with a newline).
pub fn format_files_grouped(files: &[&FileRecord], include_metadata: bool) -> String {
    let mut groups: Vec<(&str, Vec<&FileRecord>)> = Vec::new();
    for &file in files {
        let language = file.language.as_str();
        match groups.iter_mut().find(|(l, _)| *l == language) {
            Some((_, members)) => members.push(file),
            None => groups.push((language, vec![file])),
        }
    }
    groups.sort_by(|a, b| b.1.len().cmp(&a.1.len()));
    let mut lines = vec![
        format!("**Files by Language ({} total)**", files.len()),
        String::new(),
    ];
    for (language, mut members) in groups {
        lines.push(format!("**{language} ({})**", members.len()));
        members.sort_by(|a, b| locale_compare(&a.path, &b.path));
        for file in members {
            lines.push(if include_metadata {
                format!("- {} ({} symbols)", file.path, file.node_count)
            } else {
                format!("- {}", file.path)
            });
        }
        lines.push(String::new());
    }
    lines.join("\n")
}
