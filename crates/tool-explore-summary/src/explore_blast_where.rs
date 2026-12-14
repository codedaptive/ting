//! Where a blast-radius entry's non-test callers live: code files, then template views in a slot of their own.
use crate::{explore_blast_file_list, explore_blast_more, is_template_view_file};
use shared_files::is_test_file;

/// The fork's `where` text (`src/mcp/tools.ts`): ` in <code files>` and `; <n> views: <view files>` (` in` when
/// there is no code caller), each capped at four files; test files are left out.
///
/// A view depends on a helper across a layer and is easily outnumbered by same-language callers, so one flat cap
/// could show none of a helper's views; views get their own slot.
pub(crate) fn explore_blast_where(files: &[String]) -> String {
    let (views, code): (Vec<&String>, Vec<&String>) =
        files.iter().filter(|p| !is_test_file(p)).partition(|p| is_template_view_file(p));
    let code_part = if code.is_empty() {
        String::new()
    } else {
        format!(" in {}{}", explore_blast_file_list(&code, 4), explore_blast_more(code.len(), 4, " more"))
    };
    if views.is_empty() {
        return code_part;
    }
    format!(
        "{code_part}{} {} view{}: {}{}",
        if code.is_empty() { " in" } else { ";" },
        views.len(),
        if views.len() == 1 { "" } else { "s" },
        explore_blast_file_list(&views, 4),
        explore_blast_more(views.len(), 4, "")
    )
}
