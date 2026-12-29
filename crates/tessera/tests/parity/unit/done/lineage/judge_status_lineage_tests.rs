// codechi:test zut
use crate::done::lineage::{judge_status_lineage, LineageRun};
use crate::done::RuleOutcome::{self, Fail, NotRun, Pass};

const G1: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const G2: &str = "2222222222222222222222222222222222222222222222222222222222222222";
const G3: &str = "3333333333333333333333333333333333333333333333333333333333333333";
const G4: &str = "4444444444444444444444444444444444444444444444444444444444444444";
const RIGHT: &str = r#"{"initialized":true,"lineage":[
{"branch":"zone/z","parent":null,"scopeDigest":"s","newest":{"id":"$G1","commit":"c1","state":"published"},"inProgress":null,"pinned":{"id":"$G1","commit":"c1","state":"published"}},
{"branch":"req/z/r2","parent":"$G1","scopeDigest":"s","newest":{"id":"$G3","commit":"c3","state":"published"},"inProgress":{"id":"$G4","commit":"c4","state":"preparing"},"pinned":{"id":"$G2","commit":"c2","state":"published"}}
],"indexState":[{"folder":"/w/L3","writes":2,"generation":1},{"folder":"req/z/r2","writes":1,"graph":"$G2"},{"folder":"zone/z","writes":1,"graph":"$G1"}]}"#;

const ONE_ENTRY: &str = r#"{"initialized":true,"lineage":[
{"branch":"zone/z","parent":null,"scopeDigest":"s","newest":{"id":"$G1","commit":"c1","state":"published"},"inProgress":null,"pinned":{"id":"$G1","commit":"c1","state":"published"}}
],"indexState":[{"folder":"/w/L3","writes":2,"generation":1},{"folder":"req/z/r2","writes":1,"graph":"$G2"},{"folder":"zone/z","writes":1,"graph":"$G1"}]}"#;

#[test]
fn zut_judge_status_lineage() {
    let expand = |json: &str| json.replace("$G1", G1).replace("$G2", G2).replace("$G3", G3).replace("$G4", G4);
    let right = expand(RIGHT);
    let absent_graph = right.replace(&format!(r#",{{"folder":"zone/z","writes":1,"graph":"{G1}"}}"#), "");
    let late_index = format!(r#"{},"notReadInTime":["indexState"]}}"#, right.split_once(",\"indexState\":").unwrap().0);
    let short_digest = &G2[..63];
    let non_hex_digest = G2.replacen('2', "g", 1);
    let level_3 = "r/level-3/head-fresh/status";
    let row = "r/lineage/level-3/head-fresh";
    let mut failed = Vec::new();
    for (case, step, stdout, want) in [
        ("right lineage", level_3, right.clone(), Some((row, Pass))),
        (
            "missing entry",
            level_3,
            expand(ONE_ENTRY),
            Some((row, Fail("level 3: lineage has 1 entries, want 2 (zone/z req/z/r2)".into()))),
        ),
        (
            "wrong branch",
            level_3,
            right.replace(r#""branch":"req/z/r2""#, r#""branch":"req/z/rX""#),
            Some((row, Fail("level 3 entry 2 branch: req/z/rX, want req/z/r2".into()))),
        ),
        (
            "parent differs from the indexState graph above",
            level_3,
            right.replace(&format!(r#""parent":"{G1}""#), &format!(r#""parent":"{G2}""#)),
            Some((row, Fail(format!("level 3 entry 2 parent: {G2}, want {G1} (graph of zone/z)")))),
        ),
        (
            "newest not published",
            level_3,
            right.replace(r#""commit":"c3","state":"published""#, r#""commit":"c3","state":"preparing""#),
            Some((row, Fail("level 3 entry 2 newest state: preparing, want published".into()))),
        ),
        (
            "pinned in progress",
            level_3,
            right.replace(&format!(r#""inProgress":{{"id":"{G4}""#), &format!(r#""inProgress":{{"id":"{G2}""#)),
            Some((row, Fail(format!("level 3 entry 2 pinned: is the inProgress graph {G2}")))),
        ),
        (
            "trunk has a parent",
            level_3,
            right.replace(r#""parent":null"#, r#""parent":"x""#),
            Some((row, Fail("level 3 entry 1 parent: x, want null (trunk)".into()))),
        ),
        (
            "newest has no commit",
            level_3,
            right.replace(r#""commit":"c3""#, r#""commit":"""#),
            Some((row, Fail("level 3 entry 2 newest: no commit".into()))),
        ),
        (
            "pinned publishing",
            level_3,
            right.replace(r#""commit":"c2","state":"published""#, r#""commit":"c2","state":"publishing""#),
            Some((row, Fail("level 3 entry 2 pinned state: publishing, want published".into()))),
        ),
        (
            "newest has no id",
            level_3,
            right.replace(&format!(r#""newest":{{"id":"{G3}","#), r#""newest":{"#),
            Some((row, Fail("level 3 entry 2 newest: no id".into()))),
        ),
        (
            "newest with null id",
            level_3,
            right.replace(&format!(r#""newest":{{"id":"{G3}","#), r#""newest":{"id":null,"#),
            Some((row, Fail("level 3 entry 2 newest: no id".into()))),
        ),
        (
            "pinned with null id",
            level_3,
            right.replace(&format!(r#""pinned":{{"id":"{G2}","#), r#""pinned":{"id":null,"#),
            Some((row, Fail("level 3 entry 2 pinned: no id".into()))),
        ),
        (
            "integer id on pinned",
            level_3,
            right.replace(&format!(r#""pinned":{{"id":"{G2}","#), r#""pinned":{"id":2,"#),
            Some((row, Fail("level 3 entry 2 pinned id: 2, want a 64-hex graph identity".into()))),
        ),
        (
            "malformed digest on pinned",
            level_3,
            right.replace(&format!(r#""pinned":{{"id":"{G2}","#), r#""pinned":{"id":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA","#),
            Some((row, Fail("level 3 entry 2 pinned id: AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA, want a 64-hex graph identity".into()))),
        ),
        (
            "short digest on pinned",
            level_3,
            right.replace(&format!(r#""pinned":{{"id":"{G2}","#), &format!(r#""pinned":{{"id":"{short_digest}","#)),
            Some((row, Fail(format!("level 3 entry 2 pinned id: {short_digest}, want a 64-hex graph identity")))),
        ),
        (
            "non-hex letter on pinned",
            level_3,
            right.replace(&format!(r#""pinned":{{"id":"{G2}","#), &format!(r#""pinned":{{"id":"{non_hex_digest}","#)),
            Some((row, Fail(format!("level 3 entry 2 pinned id: {non_hex_digest}, want a 64-hex graph identity")))),
        ),
        (
            "null newest",
            level_3,
            right.replace(&format!(r#""newest":{{"id":"{G3}","commit":"c3","state":"published"}}"#), r#""newest":null"#),
            Some((row, Pass)),
        ),
        (
            "null pinned with inProgress",
            level_3,
            right.replace(&format!(r#""pinned":{{"id":"{G2}","commit":"c2","state":"published"}}"#), r#""pinned":null"#),
            Some((row, Pass)),
        ),
        (
            "preparing inProgress with null id",
            level_3,
            right.replace(&format!(r#""inProgress":{{"id":"{G4}","#), r#""inProgress":{"id":null,"#),
            Some((row, Pass)),
        ),
        (
            "preparing inProgress with null id and null pinned",
            level_3,
            right.replace(&format!(r#""inProgress":{{"id":"{G4}","#), r#""inProgress":{"id":null,"#)
                .replace(&format!(r#""pinned":{{"id":"{G2}","commit":"c2","state":"published"}}"#), r#""pinned":null"#),
            Some((row, Pass)),
        ),
        (
            "publishing inProgress with null id",
            level_3,
            right.replace(
                &format!(r#""inProgress":{{"id":"{G4}","commit":"c4","state":"preparing"}}"#),
                r#""inProgress":{"id":null,"commit":"c4","state":"publishing"}"#,
            ),
            Some((row, Fail("level 3 entry 2 inProgress: no id".into()))),
        ),
        (
            "entry 2 parent null",
            level_3,
            right.replace(&format!(r#""parent":"{G1}""#), r#""parent":null"#),
            Some((row, Fail(format!("level 3 entry 2 parent: null, want {G1} (graph of zone/z)")))),
        ),
        (
            "entry 2 parent null without graph above",
            level_3,
            absent_graph.replace(&format!(r#""parent":"{G1}""#), r#""parent":null"#),
            Some((row, Pass)),
        ),
        (
            "entry 2 parent distinct without graph above",
            level_3,
            absent_graph.replace(&format!(r#""parent":"{G1}""#), &format!(r#""parent":"{G2}""#)),
            Some((row, Pass)),
        ),
        (
            "entry 2 parent malformed without graph above",
            level_3,
            absent_graph.replace(&format!(r#""parent":"{G1}""#), r#""parent":"gz""#),
            Some((row, Fail("level 3 entry 2 parent: gz, want null or a 64-hex graph identity".into()))),
        ),
        (
            "entry 2 parent valid with late indexState",
            level_3,
            late_index.clone(),
            Some((row, NotRun("indexState not read in time".into()))),
        ),
        (
            "entry 2 parent malformed with late indexState",
            level_3,
            late_index.replace(&format!(r#""parent":"{G1}""#), r#""parent":"gz""#),
            Some((row, Fail("level 3 entry 2 parent: gz, want null or a 64-hex graph identity".into()))),
        ),
        (
            "entry 2 parent malformed",
            level_3,
            right.replace(&format!(r#""parent":"{G1}""#), r#""parent":"gz""#),
            Some((row, Fail(format!("level 3 entry 2 parent: gz, want {G1} (graph of zone/z)")))),
        ),
        (
            "unpinned middle step",
            "r/level-4/head-fresh/status",
            expand(r#"{"initialized":true,"lineage":[
{"branch":"zone/z","parent":null,"scopeDigest":"s","newest":{"id":"$G1","commit":"c1","state":"published"},"inProgress":null,"pinned":{"id":"$G1","commit":"c1","state":"published"}},
{"branch":"req/z/r2","parent":"$G1","scopeDigest":"s","newest":null,"inProgress":null,"pinned":null},
{"branch":"req/z/r3","parent":null,"scopeDigest":"s","newest":{"id":"$G3","commit":"c3","state":"published"},"inProgress":null,"pinned":{"id":"$G3","commit":"c3","state":"published"}}
],"indexState":[{"folder":"zone/z","graph":"$G1"},{"folder":"req/z/r2","graph":"$G2"}]}"#),
            Some(("r/lineage/level-4/head-fresh", Fail(format!("level 4 entry 3 parent: null, want {G2} (graph of req/z/r2)")))),
        ),
        ("level 1", "r/level-1/head-fresh/status", right.clone(), None),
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
