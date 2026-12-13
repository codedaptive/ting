use crate::done::{render_verdicts, RuleOutcome, RuleVerdict};

fn verdict(rule: u8, answer: &str, line: Option<usize>, outcome: RuleOutcome, owner: &str) -> RuleVerdict {
    RuleVerdict { rule, answer: answer.to_string(), line, outcome, owner: owner.to_string() }
}

fn zut_render_verdicts() {
    let fail = |why: &str| RuleOutcome::Fail(why.to_string());
    let not_run = |why: &str| RuleOutcome::NotRun(why.to_string());
    for (case, item, verdicts, expected) in [
        (
            "PASS with and without a line",
            13,
            vec![
                verdict(45, "callers/q1", Some(3), RuleOutcome::Pass, "tools a.rs:6"),
                verdict(47, "orphans/q2", None, RuleOutcome::Pass, "tools b.rs:9"),
            ],
            "rule 45 callers/q1: PASS (line 3; tools a.rs:6)\n\
             rule 47 orphans/q2: PASS (tools b.rs:9)\n\
             done-13: judged 2 answers, 2 PASS, 0 FAIL, 0 NOT RUN\n",
        ),
        (
            "a FAIL with a line",
            14,
            vec![verdict(49, "impact/q3", Some(12), fail("edge not marked"), "tools c.rs:4")],
            "rule 49 impact/q3: FAIL: edge not marked (line 12; tools c.rs:4)\n\
             done-14: judged 1 answers, 0 PASS, 1 FAIL, 0 NOT RUN\n",
        ),
        (
            "a FAIL with no line",
            15,
            vec![verdict(56, "case/cut-short/2", None, fail("shown as finished"), "sync d.rs:20")],
            "rule 56 case/cut-short/2: FAIL: shown as finished (sync d.rs:20)\n\
             done-15: judged 1 answers, 0 PASS, 1 FAIL, 0 NOT RUN\n",
        ),
        (
            "NOT RUN with and without a line",
            15,
            vec![
                verdict(56, "case/cut-short/index", None, not_run("the build was not killed"), "sync g.rs:1"),
                verdict(55, "case/branch-switch/at-once-node", Some(7), not_run("no race"), "tools h.rs:5"),
            ],
            "rule 56 case/cut-short/index: NOT RUN: the build was not killed (sync g.rs:1)\n\
             rule 55 case/branch-switch/at-once-node: NOT RUN: no race (line 7; tools h.rs:5)\n\
             done-15: judged 2 answers, 0 PASS, 0 FAIL, 2 NOT RUN\n",
        ),
        (
            "three verdicts on one answer count as one answer",
            13,
            vec![
                verdict(45, "affected/q4", Some(1), fail("no completeness line"), "tools e.rs:2"),
                verdict(48, "affected/q4", Some(1), RuleOutcome::Pass, "tools f.rs:7"),
                verdict(46, "affected/q4", None, not_run("not cut short"), "tools i.rs:3"),
            ],
            "rule 45 affected/q4: FAIL: no completeness line (line 1; tools e.rs:2)\n\
             rule 48 affected/q4: PASS (line 1; tools f.rs:7)\n\
             rule 46 affected/q4: NOT RUN: not cut short (tools i.rs:3)\n\
             done-13: judged 1 answers, 1 PASS, 1 FAIL, 1 NOT RUN\n",
        ),
    ] {
        assert_eq!(render_verdicts(item, &verdicts), expected, "{case}");
    }
}

case_table! {
    zut_render_verdicts,
}
