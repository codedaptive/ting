// codechi:test zut
use crate::done::lineage::{judge_status_lineage, LineageRun};
use crate::done::RuleOutcome::{self, Fail, NotRun, Pass};

const RIGHT: &str = r#"{"initialized":true,"lineage":[
{"branch":"zone/z","parent":null,"scopeDigest":"s","newest":{"id":1,"commit":"c1","state":"published"},"inProgress":null,"pinned":{"id":1,"commit":"c1","state":"published"}},
{"branch":"req/z/r2","parent":"gz","scopeDigest":"s","newest":{"id":3,"commit":"c3","state":"published"},"inProgress":{"id":4,"commit":"c4","state":"preparing"},"pinned":{"id":2,"commit":"c2","state":"published"}}
],"indexState":[{"folder":"/w/L3","writes":2,"generation":1},{"folder":"req/z/r2","writes":1,"graph":"g2"},{"folder":"zone/z","writes":1,"graph":"gz"}]}"#;

const ONE_ENTRY: &str = r#"{"initialized":true,"lineage":[
{"branch":"zone/z","parent":null,"scopeDigest":"s","newest":{"id":1,"commit":"c1","state":"published"},"inProgress":null,"pinned":{"id":1,"commit":"c1","state":"published"}}
],"indexState":[{"folder":"/w/L3","writes":2,"generation":1},{"folder":"req/z/r2","writes":1,"graph":"g2"},{"folder":"zone/z","writes":1,"graph":"gz"}]}"#;

#[test]
fn zut_judge_status_lineage() {
    let level_3 = "r/level-3/head-fresh/status";
    let row = "r/lineage/level-3/head-fresh";
    let mut failed = Vec::new();
    for (case, step, stdout, want) in [
        ("right lineage", level_3, RIGHT.to_owned(), Some((row, Pass))),
        (
            "missing entry",
            level_3,
            ONE_ENTRY.to_owned(),
            Some((row, Fail("level 3: lineage has 1 entries, want 2 (zone/z req/z/r2)".into()))),
        ),
        (
            "wrong branch",
            level_3,
            RIGHT.replace(r#""branch":"req/z/r2""#, r#""branch":"req/z/rX""#),
            Some((row, Fail("level 3 entry 2 branch: req/z/rX, want req/z/r2".into()))),
        ),
        (
            "wrong parent link",
            level_3,
            RIGHT.replace(r#""parent":"gz""#, r#""parent":"g2""#),
            Some((row, Fail("level 3 entry 2 parent: g2, want gz (graph of zone/z)".into()))),
        ),
        (
            "newest not published",
            level_3,
            RIGHT.replace(r#""commit":"c3","state":"published""#, r#""commit":"c3","state":"preparing""#),
            Some((row, Fail("level 3 entry 2 newest state: preparing, want published".into()))),
        ),
        (
            "pinned in progress",
            level_3,
            RIGHT.replace(r#""inProgress":{"id":4"#, r#""inProgress":{"id":2"#),
            Some((row, Fail("level 3 entry 2 pinned: is the inProgress graph 2".into()))),
        ),
        (
            "trunk has a parent",
            level_3,
            RIGHT.replace(r#""parent":null"#, r#""parent":"x""#),
            Some((row, Fail("level 3 entry 1 parent: x, want null (trunk)".into()))),
        ),
        (
            "newest has no commit",
            level_3,
            RIGHT.replace(r#""commit":"c3""#, r#""commit":"""#),
            Some((row, Fail("level 3 entry 2 newest: no commit".into()))),
        ),
        (
            "pinned publishing",
            level_3,
            RIGHT.replace(r#""commit":"c2","state":"published""#, r#""commit":"c2","state":"publishing""#),
            Some((row, Fail("level 3 entry 2 pinned state: publishing, want published".into()))),
        ),
        (
            "newest has no id",
            level_3,
            RIGHT.replace(r#""newest":{"id":3,"#, r#""newest":{"#),
            Some((row, Fail("level 3 entry 2 newest: no id".into()))),
        ),
        (
            "pinned id malformed",
            level_3,
            RIGHT.replace(r#""pinned":{"id":2,"#, r#""pinned":{"id":"g2","#),
            Some((row, Fail("level 3 entry 2 pinned id: g2, want a positive integer".into()))),
        ),
        ("level 1", "r/level-1/head-fresh/status", RIGHT.to_owned(), None),
        (
            "registry not read",
            level_3,
            r#"{"initialized":true,"lineage":null,"indexState":[]}"#.to_owned(),
            Some((row, NotRun("lineage not read (registry)".into()))),
        ),
        ("text answer", level_3, "Index: abc write 1".to_owned(), None),
    ] {
        let run = LineageRun {
            name: "r".into(),
            facts: [("branches", "zone/z req/z/r2 req/z/r3"), ("levels", "3")]
                .map(|(key, value)| (key.to_owned(), value.to_owned()))
                .into(),
            steps: vec![(step.into(), format!("{stdout}\n--- exit 0 ---\n"), String::new())],
            guidance: vec![],
            ninth: vec![],
            parent_moves: vec![],
        };
        let verdicts = judge_status_lineage(&run);
        let got: Vec<(&str, RuleOutcome)> =
            verdicts.iter().map(|v| (v.answer.as_str(), v.outcome.clone())).collect();
        let owned = verdicts.iter().all(|v| {
            v.rule == 10 && v.owner == "server crates/cli-index/src/status_command/lineage_json.rs:4"
        });
        if got != Vec::from_iter(want) || !owned {
            failed.push(format!("{case}: {verdicts:?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
