use super::done_xiu_support::answers;
use crate::done::xiu::judge_unserved;
use crate::done::xiu::XiuOutcome::{Fail, Pass};
use crate::done::xiu::XiuOwner::{Imports, InlineCheck, ModulePath, OrphanedBy, ParseCheck, Reachable, References, Registry};

fn zut_judge_unserved() {
    let set = answers(&[], &[("c1", r#"{"module_path":"crate::shapes"}"#), ("b3", r#"{"orphaned":[{"id":"src/other.rs::helper","name":"helper","kind":"function","file":"src/other.rs","start_line":5,"end_line":7}]}"#)], &[]);
    let not_listed = ("not listed", Fail, Registry);
    let mut failed = Vec::new();
    for (case, listed, want) in [
        ("nothing listed", vec![], [("not listed", Fail, ParseCheck), not_listed, not_listed, not_listed, not_listed, not_listed, not_listed]),
        ("B3 listed", vec!["orphaned_by"],
            [("not listed", Fail, ParseCheck), not_listed, not_listed, ("src/other.rs::helper orphaned", Pass, OrphanedBy), not_listed, not_listed, not_listed]),
        (
            "A3 and C1 listed, only c1 answered",
            vec!["parse_check", "module_path"],
            [("no answer for a3", Fail, ParseCheck), not_listed, not_listed, not_listed, ("crate::shapes", Pass, ModulePath), not_listed, not_listed],
        ),
        (
            "all listed, only c1 and b3 answered",
            vec!["parse_check", "references", "reachable", "orphaned_by", "module_path", "imports", "inline_check"],
            [("no answer for a3", Fail, ParseCheck), ("no answer for b1", Fail, References), ("no answer for b2", Fail, Reachable),
             ("src/other.rs::helper orphaned", Pass, OrphanedBy), ("crate::shapes", Pass, ModulePath),
             ("no answer for c2", Fail, Imports), ("no answer for c3", Fail, InlineCheck)],
        ),
    ] {
        if std::panic::catch_unwind(|| {
            let listed: Vec<String> = listed.into_iter().map(String::from).collect();
            let got: Vec<_> = judge_unserved(&set, &listed)
                .into_iter()
                .map(|v| (v.id, v.spec_line, v.answer, v.outcome, v.owner))
                .collect();
            let rows = [
                ("A3-answer", ":17"),
                ("B1-answer", ":22-25"),
                ("B2-answer", ":27-29"),
                ("B3-answer", ":31"),
                ("C1-answer", ":35"),
                ("C2-answer", ":36"),
                ("C3-answer", ":37-39"),
            ];
            let want: Vec<_> = rows
                .into_iter()
                .zip(want)
                .map(|((id, line), (answer, outcome, owner))| (id.to_string(), line, answer.to_string(), outcome, owner))
                .collect();
            assert_eq!(got, want, "{case}");
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

case_table! {
    zut_judge_unserved,
}
