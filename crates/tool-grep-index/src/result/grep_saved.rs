/// Port of grep-core.ts `GrepResult.saved`: baseline indexed bytes of the hit files. Plain data; its JSON is
/// written by `grep_result_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepSaved {
    pub files: usize,
    pub baseline_chars: u64,
}
