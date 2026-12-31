// codechi:test rit
use super::format_grep_result_tests::result;
use super::zero_hit_note::zero_hit_note;
use ::tool_support::text_search::GrepTruncated;
use shared::PROGRAM_NAME;

#[test]
fn zero_hit_explains_search_and_unreadable_files() {
    let mut r = result("needle", 12, vec![], false);
    let base = "no hits for \"needle\" in 12 indexed files. The pattern may be too specific — retry with a bare symbol name or short substring (drop the receiver, full signature, and regex anchors). All indexed code was searched; use a raw grep only for unindexed files (docs, configs, brand-new files)";
    assert_eq!(zero_hit_note(&r), base);
    r.truncated = GrepTruncated { files: 1, hits: 0 };
    assert_eq!(
        zero_hit_note(&r),
        format!(
            "{base} — note: 1 indexed file could not be read (stale index? run {PROGRAM_NAME} sync)"
        )
    );
    r.truncated.files = 2;
    assert_eq!(
        zero_hit_note(&r),
        format!(
            "{base} — note: 2 indexed files could not be read (stale index? run {PROGRAM_NAME} sync)"
        )
    );
}
