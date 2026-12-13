use crate::done::xiu::summary_line;
use crate::done::xiu::XiuOutcome::{self, ByReview, Diagnostic, Fail, Pass};
use crate::done::xiu::{XiuOwner, XiuVerdict};

fn zut_summary_line() {
    for (case, outcomes, want) in [
        ("none", vec![], "done-11: judged 0 requirements plus 0 diagnostic: 0 PASS, 0 FAIL, 0 by review"),
        (
            "mixed",
            vec![Pass, Fail, Pass, ByReview, Diagnostic, Fail, Pass],
            "done-11: judged 6 requirements plus 1 diagnostic: 3 PASS, 2 FAIL, 1 by review",
        ),
    ] {
        let verdicts: Vec<XiuVerdict> = outcomes
            .into_iter()
            .map(|outcome: XiuOutcome| XiuVerdict {
                id: "X".into(),
                spec_line: ":5",
                outcome,
                answer: String::new(),
                owner: XiuOwner::Nobody,
            })
            .collect();
        assert_eq!(summary_line(&verdicts), want, "{case}");
    }
}

case_table! {
    zut_summary_line,
}
