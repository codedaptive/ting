use ::tool_grep::grep::result::GrepResult;

pub(crate) fn grep_cut_line(result: &GrepResult) -> Option<String> {
    if result.truncated.hits == 0 {
        return None;
    }
    let shown = result.total_hits;
    let all = shown + result.truncated.hits;
    Some(format!(
        "Showing {shown} of {all} hits; pass --limit {all} to show all."
    ))
}
