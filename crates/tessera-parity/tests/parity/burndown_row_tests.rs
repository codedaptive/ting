//! One PARITY_BURNDOWN row: date, commit, matched over total, judged and reported, each excluding scenarios, then
//! `<tool> d/q` (judged over compared) for the seven C2 tools in order, with 0/0 for a missing tool, and the unresolved
//! count over every tool, including scenarios.
use crate::burndown_row::burndown_row;
use crate::tool_tally::ToolTally;

fn row(tool: &str, compared: usize, different: usize, k28: usize) -> ToolTally {
    ToolTally {
        tool: tool.into(),
        compared,
        equal: compared - different,
        different,
        known: 0,
        better: 0,
        reported: 0,
        skipped: 1,
        k28,
    }
}

fn burndown_row_writes_the_seven_tools_in_c2_order_with_the_k28_count() {
    let tallies = [
        row("callers", 3, 1, 1),
        row("explore", 4, 4, 0),
        row("node", 6, 2, 0),
        row("search", 4, 3, 2),
        row("status", 1, 0, 0),
        row("impact", 3, 3, 1),
    ];
    assert_eq!(
        burndown_row(&tallies, "2026-11-04", "7e5457a"),
        "| 2026-11-04 | 7e5457a | matched 8/27 | judged 13 | reported 0 | status 0/1 | files 0/0 | search 3/4 | callers 1/3 | callees 0/0 | impact 3/3 | node 2/6 | unresolved 4 |\n"
    );
}

fn burndown_row_matches_known_better_and_reported_and_excludes_scenarios_but_counts_their_k28() {
    let tallies = [
        ToolTally {
            tool: "status".into(),
            compared: 5,
            equal: 1,
            different: 1,
            known: 1,
            better: 1,
            reported: 1,
            skipped: 0,
            k28: 1,
        },
        ToolTally {
            tool: "scenarios".into(),
            compared: 4,
            equal: 2,
            different: 1,
            known: 0,
            better: 0,
            reported: 1,
            skipped: 0,
            k28: 2,
        },
    ];
    assert_eq!(
        burndown_row(&tallies, "2026-11-12", "abc123"),
        "| 2026-11-12 | abc123 | matched 4/5 | judged 1 | reported 1 | status 1/5 | files 0/0 | search 0/0 | callers 0/0 | callees 0/0 | impact 0/0 | node 0/0 | unresolved 3 |\n"
    );
}

fn burndown_row_counts_skipped_only_tool_in_total_not_matched() {
    let tallies = [ToolTally {
        tool: "grep".into(),
        compared: 0,
        equal: 0,
        different: 0,
        known: 0,
        better: 0,
        reported: 0,
        skipped: 4,
        k28: 0,
    }];
    assert_eq!(
        burndown_row(&tallies, "2026-11-12", "abc123"),
        "| 2026-11-12 | abc123 | matched 0/4 | judged 0 | reported 0 | status 0/0 | files 0/0 | search 0/0 | callers 0/0 | callees 0/0 | impact 0/0 | node 0/0 | unresolved 0 |\n"
    );
}

case_table! {
    burndown_row_writes_the_seven_tools_in_c2_order_with_the_k28_count,
    burndown_row_matches_known_better_and_reported_and_excludes_scenarios_but_counts_their_k28,
    burndown_row_counts_skipped_only_tool_in_total_not_matched,
}
