use super::done_xiu_support::answers;
use crate::done::xiu::judge_index_writes;
use crate::done::xiu::XiuOutcome::Diagnostic;
use crate::done::xiu::XiuOwner::IndexWrites;

fn zut_judge_index_writes() {
    let list = "d1  .ccting/ccting.db\nw1  .ccting/ccting.db-wal\n";
    for (case, facts, after, answer) in [
        ("unchanged", [("index.after_list", "I1"), ("index.after_reads", "I1")], list, "index unchanged by the read calls"),
        (
            "wal written and lock added",
            [("index.after_list", "I1"), ("index.after_reads", "I2")],
            "d1  .ccting/ccting.db\nw2  .ccting/ccting.db-wal\nl1  .ccting/lock\n",
            "the read calls wrote the index: added .ccting/lock, changed .ccting/ccting.db-wal",
        ),
        (
            "wal gone",
            [("index.after_list", "I1"), ("index.after_reads", "I2")],
            "d1  .ccting/ccting.db\n",
            "the read calls wrote the index: added none, changed none, removed .ccting/ccting.db-wal",
        ),
        (
            "no digest",
            [("index.after_list", "I1"), ("index.before", "I1")],
            list,
            "no fact index.after_list or index.after_reads",
        ),
    ] {
        let mut set = answers(&facts, &[], &[]);
        set.manifests.insert("index.after_list".into(), list.into());
        set.manifests.insert("index.after_reads".into(), after.into());
        let got: Vec<_> = judge_index_writes(&set)
            .into_iter()
            .map(|v| (v.id, v.spec_line, v.outcome, v.answer, v.owner))
            .collect();
        let want = ("D-index-writes".to_string(), "diagnostic", Diagnostic, answer.to_string(), IndexWrites);
        assert_eq!(got, [want], "{case}");
    }
}

case_table! {
    zut_judge_index_writes,
}
