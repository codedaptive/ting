/// Port of grep-core.ts `GrepResult.truncated`: unreadable files and dropped hits. Plain data; its JSON is
/// written by `grep_result_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepTruncated {
    pub files: usize,
    pub hits: usize,
}
