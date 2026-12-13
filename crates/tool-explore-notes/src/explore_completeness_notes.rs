//! Progressively shorter honest completeness notes, preserving named follow-up targets as room permits.
use crate::{shortest_unique_suffixes, ExplorePartialFile};
use tool_support_text::follow_up_name;
pub fn explore_completeness_notes(
    files_included: usize,
    trimmed: &[ExplorePartialFile],
    known_paths: &[String],
) -> Vec<String> {
    let files = match files_included {
        0 => "these files".into(),
        1 => "1 file".into(),
        n => format!("{n} files"),
    };
    if trimmed.is_empty() {
        return vec![format!("> **Complete source for {files} is included above — do NOT re-read them.** If your question also needs files/symbols listed under \"Not shown above\" (or any area this call didn't cover), make ANOTHER explore targeting those names — it returns the same source with line numbers and is cheaper and more complete than reading.")];
    }
    let mut paths = known_paths.to_vec();
    paths.extend(trimmed.iter().map(|t| t.file_path.clone()));
    let labels = shortest_unique_suffixes(&paths);
    let mut files_named = trimmed
        .iter()
        .take(3)
        .map(|t| format!("`{}`", labels.get(&t.file_path).map_or(t.file_path.as_str(), String::as_str)))
        .collect::<Vec<_>>()
        .join(", ");
    if trimmed.len() > 3 {
        files_named.push_str(&format!(" +{} more", trimmed.len() - 3));
    }
    let mut names = Vec::new();
    for t in trimmed {
        for e in &t.elided {
            if names.len() >= 4 {
                break;
            }
            if !(e.spine || e.importance >= 9.0)
                || matches!(
                    e.kind.as_str(),
                    "file"
                        | "module"
                        | "namespace"
                        | "class"
                        | "struct"
                        | "union"
                        | "interface"
                        | "protocol"
                        | "trait"
                )
            {
                continue;
            }
            let name = follow_up_name(&e.name, &e.kind, e.qualified_name.as_deref());
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    let head = format!("> **Verbatim source for {files} is included above — treat it as already Read.**");
    let what = "gap markers and file headers name what was elided";
    let tail="For those, or anything under \"Not shown above\", make ANOTHER explore with those exact names instead of reading the files — it returns their source with line numbers.";
    let with_files = format!("{head} Trimmed for size: {files_named}; {what}");
    let mut out = Vec::new();
    if !names.is_empty() {
        out.push(format!(
            "{with_files} (e.g. {}). {tail}",
            names.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ")
        ));
    }
    out.push(format!("{with_files}. {tail}"));
    out.push(format!("{head} Some sections were trimmed for size; {what}. {tail}"));
    out
}
