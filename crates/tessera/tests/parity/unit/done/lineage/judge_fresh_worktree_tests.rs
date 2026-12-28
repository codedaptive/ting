// codechi:test zut
use crate::done::lineage::{judge_fresh_worktree, LineageRun};
use crate::done::RuleOutcome::{Fail, Pass};
use crate::done::RuleVerdict;

const CALL: &str = "server crates/server-host/src/protocol/cli_root.rs:127";
const NO_QUEUED: &str = "recorded: no queued answer came before the folder was ready";
const JOB: &str = "sync crates/builder/src/builder/request_layer_build.rs:31";
const ANSWERS: &str = "parity crates/tessera/tests/parity/scenarios/lineage/level_compare.sh";
const STATE: &str = "tools crates/tool-support/src/completeness/index_state_json.rs:18";
const PASSING: [(&str, u8, &str); 7] = [
    ("first-call", 39, CALL),
    ("status", 39, CALL),
    ("ready", 39, CALL),
    ("open-job", 11, JOB),
    ("no-full-build", 11, JOB),
    ("answers", 11, ANSWERS),
    ("own-commit", 53, STATE),
];
const FACTS: [(&str, &str); 12] = [
    ("shape_levels", "3"),
    ("fresh_worktree", "cut"),
    ("fresh_root", "/w/run/levels/3-fresh"),
    ("fresh_common_dir", "/w/run/clone/.git"),
    ("fresh_parent", "lineage-request"),
    ("fresh_commit", "c0ffee"),
    ("fresh_first_call_exit", "75"),
    ("fresh_first_call_note", "queued"),
    ("fresh_status", "taken exit 75"),
    ("seconds_fresh_ready", "4"),
    ("fresh_ready_exit", "0"),
    ("fresh_job", OPEN),
];
const OPEN: &str = "2026-12-24T10:00:01Z job start open /w/run/levels/3-fresh/";
const PARENT_SYNC: &str = "2026-12-24T10:00:00Z job start sync /w/run/levels/2-request";
const SYNC: &str = "2026-12-24T10:00:00Z job start sync /w/run/levels/3-fresh";
const COLD: &str = "2026-12-24T10:00:02Z job start cold-build /w/run/levels/3-fresh";
const ROOT_GRAPH: &str = "2026-12-24T10:00:03Z job start build-root-graph /w/run/clone";
const PREPARE: &str = "2026-12-24T10:00:04Z job start prepare-graph /w/run/clone/.git";
const PREPARE_AGAIN: &str = "2026-12-24T10:00:05Z job start prepare-graph /w/run/clone/.git";
const PREPARE_FOLDER: &str = "2026-12-24T10:00:05Z job start prepare-graph /w/run/levels/3-fresh";
const PREPARE_OTHER: &str = "2026-12-24T10:00:05Z job start prepare-graph /w/other/.git";
const QUERIES: &str = "query callers-root callers-callee explore node callees impact files status";
const EVERY_PART: &str = "first-call status ready open-job no-full-build answers own-commit";
const OWN: &str = concat!(
    r#"{"indexState":[{"folder":"/w/run/levels/3-fresh","revision":"c0ffee","writes":2,"generation":1},"#,
    r#"{"folder":"lineage-request","revision":"beef","writes":9,"graph":"g"}]}"#,
    "\n--- exit 0 ---\n"
);
const PARENTS: &str = concat!(
    r#"{"indexState":[{"folder":"/w/run/levels/3-fresh","revision":"beef","writes":2,"generation":1}]}"#,
    "\n--- exit 0 ---\n"
);
const OTHER_FOLDER: &str = concat!(
    r#"{"indexState":[{"folder":"/w/run/levels/2-request","revision":"c0ffee","writes":2,"generation":1}]}"#,
    "\n--- exit 0 ---\n"
);
const TEXT: &str = "Index: c0ffee write 2\n--- exit 0 ---\n";

fn listed(list: &str, name: &str) -> bool {
    list.split_whitespace().any(|item| item == name)
}

#[test]
fn zut_judge_fresh_worktree() {
    let mut failed = Vec::new();
    for (case, dropped, added, (unanswered, query_answer), absent, changed) in [
        ("all present", "", vec![], ("", OWN), "", vec![]),
        (
            "a building note",
            "fresh_first_call_note",
            vec![("fresh_first_call_note", "building")],
            ("", OWN),
            "",
            vec![],
        ),
        (
            "first call answered at once",
            "fresh_first_call_exit fresh_first_call_note",
            vec![
                ("fresh_first_call_exit", "0"),
                ("fresh_first_call_note", "none"),
            ],
            ("", OWN),
            "",
            vec![(
                "first-call",
                Fail("first call exit 0 with note none, want 75 with queued or building".into()),
                CALL,
            )],
        ),
        (
            "exit 75 without a build note",
            "fresh_first_call_note",
            vec![("fresh_first_call_note", "none")],
            ("", OWN),
            "",
            vec![(
                "first-call",
                Fail("first call exit 75 with note none, want 75 with queued or building".into()),
                CALL,
            )],
        ),
        (
            "status exit 1",
            "fresh_status",
            vec![("fresh_status", "taken exit 1")],
            ("", OWN),
            "",
            vec![(
                "status",
                Fail("status taken exit 1, want taken exit 75".into()),
                CALL,
            )],
        ),
        (
            "status not taken",
            "fresh_status",
            vec![("fresh_status", "not taken: no queued answer before ready")],
            ("", OWN),
            "",
            vec![("status", Pass, NO_QUEUED)],
        ),
        (
            "status missing",
            "fresh_status",
            vec![],
            ("", OWN),
            "",
            vec![("status", Fail("missing fresh_status".into()), CALL)],
        ),
        (
            "seconds not a number",
            "seconds_fresh_ready",
            vec![("seconds_fresh_ready", "soon")],
            ("", OWN),
            "",
            vec![(
                "ready",
                Fail(
                    "ready exit 0 after soon seconds, want exit 0 after a whole number of seconds"
                        .into(),
                ),
                CALL,
            )],
        ),
        (
            "query failed",
            "seconds_fresh_ready fresh_ready_exit fresh_status fresh_first_call_exit fresh_first_call_note",
            vec![
                ("fresh_first_call_exit", "1"),
                ("fresh_first_call_note", "none"),
                ("fresh_ready_exit", "1"),
                ("fresh_status", "not taken: query exit 1"),
            ],
            ("", TEXT),
            "",
            vec![
                (
                    "first-call",
                    Fail("first call exit 1 with note none, want 75 with queued or building".into()),
                    CALL,
                ),
                ("status", Fail("status not taken: query exit 1".into()), CALL),
                (
                    "ready",
                    Fail("ready exit 1, want 0; answer in r/fresh-worktree/probe.txt".into()),
                    CALL,
                ),
                (
                    "own-commit",
                    Fail("no answer names its state".into()),
                    STATE,
                ),
            ],
        ),
        (
            "ready answer not JSON",
            "fresh_ready_exit",
            vec![("fresh_ready_exit", "0 not JSON")],
            ("", OWN),
            "",
            vec![(
                "ready",
                Fail(
                    "ready answer not JSON, want a parityLineage hit; answer in r/fresh-worktree/probe.txt"
                        .into(),
                ),
                CALL,
            )],
        ),
        (
            "ready answer without the symbol",
            "fresh_ready_exit",
            vec![("fresh_ready_exit", "0 without parityLineage4")],
            ("", OWN),
            "",
            vec![(
                "ready",
                Fail(
                    "ready answer without parityLineage4, want a parityLineage hit; answer in r/fresh-worktree/probe.txt"
                        .into(),
                ),
                CALL,
            )],
        ),
        (
            "the folder's first job is a sync",
            "fresh_job",
            vec![
                ("fresh_job", PARENT_SYNC),
                ("fresh_job", SYNC),
                ("fresh_job", OPEN),
            ],
            ("", OWN),
            "",
            vec![(
                "open-job",
                Fail(format!("the folder's first job is not open: {SYNC}")),
                JOB,
            )],
        ),
        (
            "no job for the folder",
            "fresh_job",
            vec![("fresh_job", PARENT_SYNC)],
            ("", OWN),
            "",
            vec![(
                "open-job",
                Fail("no job start line for /w/run/levels/3-fresh".into()),
                JOB,
            )],
        ),
        (
            "full builds after the open",
            "",
            vec![
                ("fresh_job", COLD),
                ("fresh_job", ROOT_GRAPH),
                ("fresh_job", PREPARE),
            ],
            ("", OWN),
            "",
            vec![(
                "no-full-build",
                Fail(format!("full build jobs: {COLD}, {ROOT_GRAPH}")),
                JOB,
            )],
        ),
        (
            "the parent's graph prepared once",
            "",
            vec![("fresh_job", PREPARE)],
            ("", OWN),
            "",
            vec![],
        ),
        (
            "a second graph prepared",
            "",
            vec![("fresh_job", PREPARE), ("fresh_job", PREPARE_AGAIN)],
            ("", OWN),
            "",
            vec![(
                "no-full-build",
                Fail(format!("full build jobs: {PREPARE_AGAIN}")),
                JOB,
            )],
        ),
        (
            "a graph prepared at the folder",
            "",
            vec![("fresh_job", PREPARE_FOLDER)],
            ("", OWN),
            "",
            vec![(
                "no-full-build",
                Fail(format!("full build jobs: {PREPARE_FOLDER}")),
                JOB,
            )],
        ),
        (
            "a graph prepared at another repository",
            "",
            vec![("fresh_job", PREPARE_OTHER)],
            ("", OWN),
            "",
            vec![(
                "no-full-build",
                Fail(format!("full build jobs: {PREPARE_OTHER}")),
                JOB,
            )],
        ),
        (
            "no common dir fact",
            "fresh_common_dir",
            vec![],
            ("", OWN),
            "",
            vec![(
                "no-full-build",
                Fail("missing fresh_common_dir".into()),
                JOB,
            )],
        ),
        (
            "two answers missing",
            "",
            vec![],
            ("node files", OWN),
            "",
            vec![(
                "answers",
                Fail("no answer: r/level-4/head-fresh/node, r/level-4/head-fresh/files".into()),
                ANSWERS,
            )],
        ),
        (
            "the parent's commit",
            "",
            vec![],
            ("", PARENTS),
            "",
            vec![(
                "own-commit",
                Fail("query: folder /w/run/levels/3-fresh revision beef".into()),
                STATE,
            )],
        ),
        (
            "another folder's layer",
            "",
            vec![],
            ("", OTHER_FOLDER),
            "",
            vec![(
                "own-commit",
                Fail("query: folder /w/run/levels/2-request revision c0ffee".into()),
                STATE,
            )],
        ),
        (
            "no answer names its state",
            "",
            vec![],
            ("", TEXT),
            "",
            vec![(
                "own-commit",
                Fail("no answer names its state".into()),
                STATE,
            )],
        ),
        (
            "a broke run leaves out what it did not record",
            "seconds_fresh_ready fresh_ready_exit fresh_job",
            vec![("broke", "fresh_worktree: not ready after 900 seconds")],
            (QUERIES, OWN),
            "ready open-job no-full-build answers own-commit",
            vec![],
        ),
        (
            "not run",
            "fresh_worktree",
            vec![(
                "fresh_worktree",
                "not run: level 9 is past the depth ceiling of 8",
            )],
            ("", OWN),
            EVERY_PART,
            vec![],
        ),
        (
            "no fresh worktree fact",
            "fresh_worktree",
            vec![],
            ("", OWN),
            EVERY_PART,
            vec![],
        ),
    ] {
        let run = LineageRun {
            name: "r".into(),
            facts: FACTS
                .into_iter()
                .filter(|(key, _)| !listed(dropped, key))
                .chain(added)
                .map(|(key, value)| (key.into(), value.into()))
                .collect(),
            steps: QUERIES
                .split_whitespace()
                .filter(|query| !listed(unanswered, query))
                .map(|query| {
                    let ting = if query == "query" { query_answer } else { TEXT };
                    (
                        format!("r/level-4/head-fresh/{query}"),
                        ting.into(),
                        TEXT.into(),
                    )
                })
                .collect(),
            guidance: vec![],
            ninth: vec![],
            parent_moves: vec![],
        };
        let want: Vec<RuleVerdict> = PASSING
            .into_iter()
            .filter(|(part, _, _)| !listed(absent, part))
            .map(|(part, rule, owner)| {
                let (outcome, owner) = changed
                    .iter()
                    .find(|(name, _, _)| *name == part)
                    .map_or((Pass, owner), |(_, outcome, owner)| {
                        (outcome.clone(), *owner)
                    });
                RuleVerdict {
                    rule,
                    answer: format!("r/fresh-worktree/{part}"),
                    line: None,
                    outcome,
                    owner: owner.into(),
                }
            })
            .collect();
        if std::panic::catch_unwind(|| assert_eq!(judge_fresh_worktree(&run), want, "{case}"))
            .is_err()
        {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
