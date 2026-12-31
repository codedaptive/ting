// codechi:test zut
use super::format_grep_header::format_grep_header;
use super::format_grep_result_tests::{codex, group, result};

#[test]
fn header_counts_distinct_paths_not_groups() {
    let mut r = codex();
    r.groups.push(group(
        "apps/mootx01/Sources/mootx01/Commands/EnableCommand.swift",
        "other",
        "L2-L3",
        0,
        &[(2, "x")],
    ));
    r.total_hits = 3;
    assert_eq!(
        format_grep_header(&r),
        "\"CodexMemoryStore\" — 3 hits in 2 symbols across 1 files (searched 103 indexed files)"
    );
    assert_eq!(
        format_grep_header(&result("empty", 5, vec![], false)),
        "\"empty\" — 0 hits in 0 symbols across 0 files (searched 5 indexed files)"
    );
}
