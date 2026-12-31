// codechi:test zut
use crate::done::lineage::{judge_ninth, LineageRun};
use crate::done::RuleOutcome::{Fail, Pass};

const LISTING: &str = "state/builder.log\t10\taa\nclone/.ccting/index.db\t20\tbb\n";

#[test]
fn zut_judge_ninth() {
    let grown = "state/builder.log\t99\tcc\nclone/.ccting/index.db\t20\tbb\n";
    let changed = "state/builder.log\t10\taa\nlevels/8-request/.ccting/a.db\t5\tdd\n";
    let level_8 = "2026-12-24T03:00:00.000Z job end index /w/run/levels/7-l7 ok\n";
    let both = format!("{level_8}2026-12-24T03:00:01.000Z job start index /w/run/levels/8-request\n");
    let pairs = |rows: [(&str, &str); 3]| -> Vec<(String, String)> {
        rows.map(|(k, v)| (k.to_owned(), v.to_owned())).into()
    };
    for (case, after, log, depth_read, want) in [
        ("clean refusal", grown, "", "refused", [Pass, Pass, Pass]),
        ("a job line for another level only", LISTING, level_8, "refused", [Pass, Pass, Pass]),
        (
            "listing changed",
            changed,
            "",
            "refused",
            [Fail("after adds levels/8-request/.ccting/a.db; removes clone/.ccting/index.db".into()), Pass, Pass],
        ),
        (
            "a job line for the ninth folder",
            LISTING,
            both.as_str(),
            "refused",
            [
                Pass,
                Fail("builder.log has a job line for the ninth level: 2026-12-24T03:00:01.000Z job start index /w/run/levels/8-request".into()),
                Pass,
            ],
        ),
        (
            "ninth claims a depth read",
            LISTING,
            "",
            "index-state",
            [Pass, Pass, Fail("ninth level claims a depth read: depth_read index-state".into())],
        ),
    ] {
        let run = LineageRun {
            name: "r".into(),
            facts: pairs([("shape_levels", "9"), ("ting_root", "/w/run/levels/8-request"), ("depth_read", depth_read)]),
            steps: vec![],
            guidance: vec![],
            ninth: pairs([("after.tsv", after), ("before.tsv", LISTING), ("builder.log", log)]),
            parent_moves: vec![],
        };
        let got = judge_ninth(&run);
        let answers: Vec<&str> = got.iter().map(|v| v.answer.as_str()).collect();
        assert_eq!(answers, ["r/ninth/listing", "r/ninth/builder-log", "r/ninth/depth"], "{case}");
        for (verdict, outcome) in got.iter().zip(want) {
            assert_eq!(verdict.rule, 81, "{case}");
            assert_eq!(verdict.owner, "store crates/shared/src/lineage/lineage_level_ceiling.rs:1", "{case}");
            assert_eq!(verdict.outcome, outcome, "{case} {}", verdict.answer);
        }
    }
    let broke_at_ninth = LineageRun {
        name: "r".into(),
        facts: pairs([
            ("shape_levels", "9"),
            ("ting_root", "/w/run/levels/8-request"),
            ("broke", "level_8: not ready after 900 seconds"),
        ]),
        steps: vec![],
        guidance: vec![],
        ninth: vec![("before.tsv".to_owned(), LISTING.to_owned())],
        parent_moves: vec![],
    };
    let got = judge_ninth(&broke_at_ninth);
    assert!(got.is_empty(), "{got:#?}");
}
