use tool_grep_index::result::GrepResult;
use shared::PROGRAM_NAME;

/// Port of grep-format.ts `zeroHitNote`, including unreadable indexed files.
pub fn zero_hit_note(result: &GrepResult) -> String {
    let base = format!("no hits for \"{}\" in {} indexed files. The pattern may be too specific — retry with a bare symbol name or short substring (drop the receiver, full signature, and regex anchors). All indexed code was searched; use a raw grep only for unindexed files (docs, configs, brand-new files)", result.pattern, result.files_searched);
    if result.truncated.files == 0 {
        return base;
    }
    format!(
        "{base} — note: {} indexed file{} could not be read (stale index? run {PROGRAM_NAME} sync)",
        result.truncated.files,
        if result.truncated.files == 1 { "" } else { "s" }
    )
}
