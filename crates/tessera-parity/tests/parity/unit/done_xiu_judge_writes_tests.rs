use super::done_xiu_support::answers;
use crate::done::xiu::judge_writes;
use crate::done::xiu::XiuOutcome::{self, Fail, Pass};

const KEYS: [&str; 6] =
    ["tree.before", "tree.after_reads", "tree.after_edit1", "tree.after_stale", "tree.after_edits", "tree.after_all"];

fn zut_judge_writes() {
    let rows: [(&str, [&str; 6], XiuOutcome, &str); 5] = [
        (
            "nothing written",
            ["T1", "T1", "T2", "T2", "T3", "T3"],
            Pass,
            "tree.before = tree.after_reads; tree.after_edit1 = tree.after_stale; tree.after_edits = tree.after_all",
        ),
        (
            "a read wrote a file",
            ["T1", "T9", "T2", "T2", "T3", "T3"],
            Fail,
            "tree.before differs from tree.after_reads: src/new.rs, src/shapes.rs; \
             tree.after_edit1 = tree.after_stale; tree.after_edits = tree.after_all",
        ),
        (
            "a stale call wrote a file",
            ["T1", "T1", "T2", "T9", "T3", "T3"],
            Fail,
            "tree.before = tree.after_reads; tree.after_edit1 differs from tree.after_stale: .git/index; \
             tree.after_edits = tree.after_all",
        ),
        (
            "a call after the edits wrote a file",
            ["T1", "T1", "T2", "T2", "T3", "T9"],
            Fail,
            "tree.before = tree.after_reads; tree.after_edit1 = tree.after_stale; \
             tree.after_edits differs from tree.after_all: src/lib.rs",
        ),
        ("no digest", ["T1", "T1", "T2", "", "T3", "T3"], Fail, "no fact tree.after_stale"),
    ];
    for (case, digests, outcome, answer) in rows {
        let facts: Vec<(&str, &str)> = KEYS.into_iter().zip(digests).filter(|(_, digest)| !digest.is_empty()).collect();
        let mut set = answers(&facts, &[], &[]);
        for (key, manifest) in [
            ("tree.before", "a1  src/lib.rs\nb1  src/shapes.rs\n"),
            ("tree.after_reads", "a1  src/lib.rs\nb2  src/shapes.rs\nc1  src/new.rs\n"),
            ("tree.after_edit1", "g1  .git/index\n"),
            ("tree.after_stale", "g2  .git/index\n"),
            ("tree.after_edits", "a1  src/lib.rs\n"),
        ] {
            set.manifests.insert(key.into(), manifest.into());
        }
        let verdicts = judge_writes(&set);
        let got: Vec<_> = verdicts.iter().map(|v| (v.id.as_str(), v.outcome, v.answer.as_str())).collect();
        assert_eq!(got, [("W1-tree", outcome, answer)], "{case}");
    }
}

case_table! {
    zut_judge_writes,
}
