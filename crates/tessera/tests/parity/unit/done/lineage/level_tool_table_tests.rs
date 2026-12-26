// codechi:test zut
use crate::done::lineage::{level_tool_table, LineageRun};
use crate::done::RuleOutcome::{Fail, NotRun, Pass};
use crate::done::{RuleOutcome, RuleVerdict};

#[test]
fn zut_level_tool_table() {
    let verdict = |answer: &str, outcome: RuleOutcome| RuleVerdict {
        rule: 11, answer: answer.into(), line: None, outcome, owner: "o".into(),
    };
    let run = |levels: &str| LineageRun {
        name: "r".into(), facts: vec![("shape_levels".into(), levels.into())],
        steps: vec![("r/edit/edited/query".into(), String::new(), String::new()),
                    ("r/edit/reverted/query".into(), String::new(), String::new())],
        guidance: vec![], ninth: vec![], parent_moves: vec![],
    };
    for (case, levels, rows, expected) in [
        ("mixed", "2", vec![
            verdict("r/level-1/head-fresh/query", Pass),
            verdict("r/level-1/head-fresh/callers-root", Fail("line 2 | changed".into())),
            verdict("r/level-1/head-fresh/callers-callee", NotRun("waiting".into())),
            verdict("r/edit/edited/query", Pass),
            verdict("r/edit/reverted/query", Fail("line 4 | different".into())),
        ], "\n| level | query | callers-root | callers-callee | explore | node | callees | impact | files | status |\n|---|---|---|---|---|---|---|---|---|---|\n| 1 | match | line 2 \\| changed | not run: waiting | no answer | no answer | no answer | no answer | no answer | no answer |\n| 2 | edit/reverted: line 4 \\| different | no answer | no answer | no answer | no answer | no answer | no answer | no answer | no answer |\n"),
        ("first non-pass", "1", vec![
            verdict("r/edit/edited/query", NotRun("later".into())),
            verdict("r/edit/reverted/query", Fail("wrong".into())),
        ], "\n| level | query | callers-root | callers-callee | explore | node | callees | impact | files | status |\n|---|---|---|---|---|---|---|---|---|---|\n| 1 | edit/edited: not run: later | no answer | no answer | no answer | no answer | no answer | no answer | no answer | no answer |\n"),
        ("all pass", "1", vec![verdict("r/edit/edited/query", Pass), verdict("r/edit/reverted/query", Pass)], "\n| level | query | callers-root | callers-callee | explore | node | callees | impact | files | status |\n|---|---|---|---|---|---|---|---|---|---|\n| 1 | match | no answer | no answer | no answer | no answer | no answer | no answer | no answer | no answer |\n"),
        ("over ceiling", "9", vec![], ""),
        ("unreadable", "unknown", vec![], ""),
    ] {
        assert_eq!(level_tool_table(&run(levels), &rows), expected, "{case}");
    }
    let given = LineageRun {
        facts: vec![("shape_levels".into(), "2".into()), ("layout".into(), "given".into())],
        steps: ["r/level-2/head-fresh/query", "r/outside-cone/committed/query", "r/outside-cone/committed/node"]
            .map(|id| (id.to_owned(), String::new(), String::new())).into(),
        ..run("2")
    };
    let rows = [
        verdict("r/level-1/head-fresh/query", Pass),
        verdict("r/level-1/head-fresh/callers-root", Fail("line 2 | changed".into())),
        verdict("r/level-2/head-fresh/query", Fail("line 7".into())),
        verdict("r/level-2/head-fresh/node", Pass),
        verdict("r/outside-cone/committed/query", Pass),
        verdict("r/outside-cone/committed/node", Fail("line 4 | different".into())),
    ];
    assert_eq!(level_tool_table(&given, &rows), "\n| level | query | callers-root | callers-callee | explore | node | callees | impact | files | status |\n|---|---|---|---|---|---|---|---|---|---|\n| 1 | match | line 2 \\| changed | no answer | no answer | no answer | no answer | no answer | no answer | no answer |\n| 2 | line 7 | no answer | no answer | no answer | match | no answer | no answer | no answer | no answer |\n| 2 cases | match | no answer | no answer | no answer | outside-cone/committed: line 4 \\| different | no answer | no answer | no answer | no answer |\n", "given");
}
