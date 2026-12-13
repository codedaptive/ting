use crate::done::xiu::judge_listing;
use crate::done::xiu::XiuOutcome::{Fail, Pass};
use crate::done::xiu::XiuOwner::{ParseCheck, Registry};

fn zut_judge_listing() {
    let a1_a4 = [Pass, Fail, Fail, Pass, Fail, Fail, Fail, Fail, Fail, Fail];
    for (case, listed, outcomes) in [
        ("bare names", ["explore", "symbol", "changed"], a1_a4),
        ("prefixed names", ["codegraph_explore", "codegraph_symbol", "codegraph_changed"], [Fail; 10]),
        ("near misses", ["symbols", "codegraph_symbolx", "ccting_changed"], [Fail; 10]),
    ] {
        let listed: Vec<String> = listed.into_iter().map(String::from).collect();
        let got: Vec<_> = judge_listing(&listed)
            .into_iter()
            .map(|verdict| (verdict.id, verdict.spec_line, verdict.outcome, verdict.owner))
            .collect();
        let rows = [
            ("A1-listed", ":13", Registry),
            ("A2-listed", ":16", Registry),
            ("A3-listed", ":17", ParseCheck),
            ("A4-listed", ":18", Registry),
            ("B1-listed", ":22", Registry),
            ("B2-listed", ":27", Registry),
            ("B3-listed", ":31", Registry),
            ("C1-listed", ":35", Registry),
            ("C2-listed", ":36", Registry),
            ("C3-listed", ":37", Registry),
        ];
        let want: Vec<_> = rows
            .into_iter()
            .zip(outcomes)
            .map(|((id, line, owner), outcome)| (id.to_string(), line, outcome, owner))
            .collect();
        assert_eq!(got, want, "{case}");
    }
}

case_table! {
    zut_judge_listing,
}
