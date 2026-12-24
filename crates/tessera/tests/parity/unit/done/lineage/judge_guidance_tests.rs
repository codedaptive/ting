// codechi:test zut
use crate::done::lineage::judge_guidance;
use crate::done::RuleOutcome::{Fail, NotRun, Pass};

#[test]
fn zut_judge_guidance() {
    let tokens = "8 ccvcslibParent LINEAGE_LEVEL_CEILING crates/shared/src/lineage/lineage_level_ceiling.rs";
    let guidance = [
        ("query".into(), "{\"results\":[]}\n--- exit 0 ---\n".into()),
        ("status".into(), format!("{{\"message\":\"lineage-develop lineage-l7 {tokens}\"}}\n--- exit 0 ---\n")),
        ("callers".into(), "--- exit 75 ---\n".into()),
        ("explore".into(), "--- exit 2 ---\n".into()),
        ("call-search".into(), format!("{{\"message\":\"lineage-develop {tokens}\"}}\n--- exit 1 ---\n")),
    ];
    for (table, want) in [
        ("nine-levels\t1.1.8\told stack\n",
            NotRun("expected difference on ting 1.1.8 (abc): old stack; seen: exit 0, want 1".into())),
        ("", Fail("exit 0, want 1".into())),
    ] {
        let got = judge_guidance("ting-plain-9", &guidance, "1.1.8 (abc)", table, &["lineage-develop", "lineage-l7"]);
        assert_eq!(got.len(), 7, "{table}");
        for (answer, outcome) in [
            ("ting-plain-9/guidance/query", want),
            ("ting-plain-9/guidance/status", Pass),
            ("ting-plain-9/guidance/callers", Fail("exit 75, want 1".into())),
            ("ting-plain-9/guidance/explore", Fail("exit 2, want 1".into())),
            ("ting-plain-9/guidance/call-search", Fail("message lacks lineage-l7".into())),
            ("ting-plain-9/guidance/call-status", Fail("no answer".into())),
            ("ting-plain-9/guidance/prompt-hook", Fail("no answer".into())),
        ] {
            let verdict = got.iter().find(|v| v.answer == answer).unwrap();
            assert_eq!(verdict.rule, 81, "{answer}");
            assert_eq!(verdict.owner, "server crates/server-host/src/overlay/layer_bases.rs:4");
            assert_eq!(verdict.outcome, outcome, "{table} {answer}");
        }
    }
}
