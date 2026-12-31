// codechi:test zut
use crate::done::lineage::{judge_parent_moves, LineageRun};
use crate::done::RuleOutcome::{self, Fail, NotRun, Pass};

const PINS: &str = "{\"indexState\":[{\"folder\":\"/r/levels/3-request\",\"generation\":1},\
    {\"folder\":\"lineage-sub-zone\",\"graph\":\"g2\"}]}\n--- exit 0 ---\n";
const MOVED: &str = "{\"indexState\":[{\"folder\":\"/r/levels/3-request\",\"generation\":1},\
    {\"folder\":\"lineage-sub-zone\",\"graph\":\"g3\"}]}\n--- exit 0 ---\n";
const NO_GRAPH: &str = "{\"indexState\":[{\"folder\":\"/r/levels/3-request\",\"generation\":1},\
    {\"folder\":\"lineage-sub-zone\"}]}\n--- exit 0 ---\n";
const LATE: &str = "{\"notReadInTime\":[\"lineage\",\"indexState\"]}\n--- exit 0 ---\n";
const ABSENT: &str = "{\"notReadInTime\":[\"lineage\"]}\n--- exit 0 ---\n";
const UNSEEN: &str = "{\"results\":[]}\n--- exit 0 ---\n";
const SEEN: &str = "{\"results\":[{\"node\":{\"name\":\"parityLineageParentMoved\"}}]}\n--- exit 0 ---\n";
const NO_RESULTS: &str = "{\"error\":\"not ready\"}\n--- exit 0 ---\n";
const PREPARE: &str = "2026-12-24T10:00:00.000Z job start prepare-graph /r/.git\n2026-12-24T10:00:01.000Z job end prepare-graph /r/.git ok\n";
const PREPARE_AGAIN: &str = "2026-12-24T10:00:02.000Z job start prepare-graph /r/.git\n";
const CHILD_SYNC: &str = "2026-12-24T10:00:01.000Z job start sync /r/levels/3-request";
const PARENT_SYNC: &str = "2026-12-24T10:00:01.000Z job start sync /r/levels/2-sub-zone";
const OTHER_FOLDER: &str = "2026-12-24T10:00:01.000Z job start cold-build /r/levels/1-zone";
const PINS_OWNER: &str = "tools crates/tool-support/src/completeness/index_state_json.rs:18";
const STATUS_DEADLINE_OWNER: &str = "server crates/server-host/src/protocol/session_cli_command.rs:50";
const MOVE_OWNER: &str = "sync crates/builder/src/builder/queue_branch_moves.rs:24";
const END_OWNER: &str = "sync crates/builder/src/builder/prepare_graph_job.rs";
const RUN_JOBS_OWNER: &str = "sync crates/builder/src/builder/run_jobs.rs:86";
const SEEN_OWNER: &str = "sync crates/index/src/overlay/layer_base_moved.rs";
const RECORDED: &str = "recorded: level k-1's own folder synced after its own HEAD moved (SPEC rule 79)";

type Row = (&'static str, RuleOutcome, &'static str);

fn recorded(shape: &'static str) -> Vec<(&'static str, &'static str)> {
    [moved(shape), vec![("parent_moves_recorded", "yes")]].concat()
}

fn moved(shape: &'static str) -> Vec<(&'static str, &'static str)> {
    vec![
        ("shape_levels", shape),
        ("parent_moves_commit", "abc123"),
        ("parent_moves_symbol", "parityLineageParentMoved"),
        ("parent_moves_parent", "/r/levels/2-sub-zone"),
        ("parent_moves_root", "/r/.git"),
    ]
}

fn files(before: &str, after: &str, answer: &str, log: &str) -> Vec<(String, String)> {
    [("answer.txt", answer), ("builder.log", log), ("pins-after.txt", after), ("pins-before.txt", before)]
        .map(|(name, text)| (name.to_owned(), text.to_owned()))
        .into()
}

fn base_rows(pins: RuleOutcome, seen: RuleOutcome, log: RuleOutcome) -> Vec<Row> {
    vec![
        ("r/parent-moves/pins", pins, PINS_OWNER),
        ("r/parent-moves/not-seen", seen, SEEN_OWNER),
        ("r/parent-moves/builder-log", log, MOVE_OWNER),
    ]
}

fn job_rows(pins: RuleOutcome, seen: RuleOutcome, log: RuleOutcome, taken: RuleOutcome, ended: RuleOutcome, ended_owner: &'static str) -> Vec<Row> {
    let mut rows = base_rows(pins, seen, log);
    rows.push(("r/parent-moves/taken", taken, MOVE_OWNER));
    rows.push(("r/parent-moves/ended-ok", ended, ended_owner));
    rows
}

fn rows(pins: RuleOutcome, seen: RuleOutcome, log: RuleOutcome) -> Vec<Row> {
    job_rows(pins, seen, log, Pass, Pass, END_OWNER)
}

#[test]
fn judge_parent_moves_rows() {
    let clean = files(PINS, PINS, UNSEEN, PREPARE);
    let late_rows = || {
        let mut result = rows(NotRun("indexState not read in time".into()), Pass, Pass);
        result[0].2 = STATUS_DEADLINE_OWNER;
        result
    };
    let mut parent_sync = rows(Pass, Pass, Pass);
    parent_sync.push(("r/parent-moves/parent-sync", Pass, RECORDED));
    let mut failed = Vec::new();
    for (case, facts, moves, want) in [
        ("shape 3 has no rows", recorded("3"), clean.clone(), vec![]),
        (
            "no record after a broke has no rows",
            vec![("shape_levels", "4"), ("broke", "level_3: x")],
            vec![],
            vec![],
        ),
        (
            "no record",
            vec![("shape_levels", "4")],
            vec![],
            vec![("r/parent-moves", Fail("no parent-moves record".into()), MOVE_OWNER)],
        ),
        ("all pass", recorded("4"), clean, rows(Pass, Pass, Pass)),
        ("pins before late", recorded("4"), files(LATE, PINS, UNSEEN, PREPARE), late_rows()),
        ("pins after late", recorded("4"), files(PINS, LATE, UNSEEN, PREPARE), late_rows()),
        ("both pins late", recorded("4"), files(LATE, LATE, UNSEEN, PREPARE), late_rows()),
        (
            "before invalid and after late",
            recorded("4"),
            files(NO_GRAPH, LATE, UNSEEN, PREPARE),
            rows(Fail("before: indexState entry 2 has no graph".into()), Pass, Pass),
        ),
        (
            "before late and after invalid",
            recorded("4"),
            files(LATE, NO_GRAPH, UNSEEN, PREPARE),
            rows(Fail("after: indexState entry 2 has no graph".into()), Pass, Pass),
        ),
        (
            "before absent and unlisted",
            recorded("4"),
            files(ABSENT, PINS, UNSEEN, PREPARE),
            rows(Fail("before: no indexState list".into()), Pass, Pass),
        ),
        (
            "after absent and unlisted",
            recorded("4"),
            files(PINS, ABSENT, UNSEEN, PREPARE),
            rows(Fail("after: no indexState list".into()), Pass, Pass),
        ),
        (
            "graph job ends failed",
            recorded("4"),
            files(PINS, PINS, UNSEEN, "2026-12-24T10:00:00.000Z job start prepare-graph /r/.git\n2026-12-24T10:00:01.000Z job end prepare-graph /r/.git failed: boom\n"),
            job_rows(Pass, Pass, Pass, Pass, Fail("prepare-graph job end on /r/.git: failed: boom".into()), END_OWNER),
        ),
        (
            "missing builder log",
            recorded("4"),
            files(PINS, PINS, UNSEEN, PREPARE).into_iter().filter(|(name, _)| name != "builder.log").collect(),
            base_rows(Pass, Pass, Fail("no parent-moves/builder.log copy".into())),
        ),
        (
            "pins moved",
            recorded("8"),
            files(PINS, MOVED, UNSEEN, PREPARE),
            rows(
                Fail("pins moved: before generation 1, lineage-sub-zone graph g2 / after generation 1, lineage-sub-zone graph g3".into()),
                Pass,
                Pass,
            ),
        ),
        (
            "pins missing the graph field",
            recorded("4"),
            files(NO_GRAPH, PINS, UNSEEN, PREPARE),
            rows(Fail("before: indexState entry 2 has no graph".into()), Pass, Pass),
        ),
        (
            "level k sees the symbol",
            recorded("9"),
            files(PINS, PINS, SEEN, PREPARE),
            rows(
                Pass,
                Fail("level k sees parityLineageParentMoved, a commit on its parent's branch".into()),
                Pass,
            ),
        ),
        (
            "answer without results",
            recorded("4"),
            files(PINS, PINS, NO_RESULTS, PREPARE),
            rows(Pass, Fail("answer has no results list".into()), Pass),
        ),
        (
            "a sync job in level k's folder",
            recorded("4"),
            files(PINS, PINS, UNSEEN, &format!("{PREPARE}{CHILD_SYNC}\n")),
            rows(
                Pass,
                Pass,
                Fail(
                    "folder job after the parent commit: 2026-12-24T10:00:01.000Z job start sync /r/levels/3-request"
                        .into(),
                ),
            ),
        ),
        (
            "no prepare-graph job",
            recorded("4"),
            files(PINS, PINS, UNSEEN, ""),
            job_rows(Pass, Pass, Pass, Fail("no prepare-graph job start on /r/.git after the parent commit".into()), Fail("no prepare-graph job start on /r/.git to end".into()), RUN_JOBS_OWNER),
        ),
        (
            "the graph job never ends",
            recorded("4"),
            files(PINS, PINS, UNSEEN, "2026-12-24T10:00:00.000Z job start prepare-graph /r/.git\n"),
            job_rows(Pass, Pass, Pass, Pass, Fail("no prepare-graph job end on /r/.git after its start".into()), RUN_JOBS_OWNER),
        ),
        (
            "two prepare-graph jobs",
            recorded("4"),
            files(PINS, PINS, UNSEEN, &format!("{PREPARE}{PREPARE_AGAIN}")),
            job_rows(Pass, Pass, Pass, Fail("2 prepare-graph job starts on /r/.git after the parent commit, want 1".into()), Pass, END_OWNER),
        ),
        (
            "a job in another folder",
            recorded("4"),
            files(PINS, PINS, UNSEEN, &format!("{PREPARE}{OTHER_FOLDER}\n")),
            rows(
                Pass,
                Pass,
                Fail(
                    "folder job after the parent commit: 2026-12-24T10:00:01.000Z job start cold-build /r/levels/1-zone"
                        .into(),
                ),
            ),
        ),
        (
            "the graph job did not end in the bound",
            [recorded("4"), vec![("parent_moves_wait", "no prepare-graph job end after 120 seconds")]].concat(),
            files(PINS, PINS, UNSEEN, PREPARE),
            job_rows(Pass, Pass, Pass, Pass, Fail("not within the bound: no prepare-graph job end after 120 seconds".into()), RUN_JOBS_OWNER),
        ),
        (
            "level k-1 syncs its own folder",
            recorded("4"),
            files(PINS, PINS, UNSEEN, &format!("{PREPARE}{PARENT_SYNC}\n")),
            parent_sync,
        ),
        (
            "no recorded branch moved, no job",
            [moved("4"), vec![("parent_moves_recorded", "no")]].concat(),
            files(PINS, PINS, UNSEEN, ""),
            base_rows(Pass, Pass, Pass),
        ),
        (
            "no recorded branch moved, the wait does not apply",
            [moved("4"), vec![("parent_moves_recorded", "no"), ("parent_moves_wait", "no job end")]].concat(),
            files(PINS, PINS, UNSEEN, ""),
            base_rows(Pass, Pass, Pass),
        ),
        (
            "no recorded branch moved, one prepare-graph job",
            [moved("4"), vec![("parent_moves_recorded", "no")]].concat(),
            files(PINS, PINS, UNSEEN, PREPARE),
            base_rows(Pass, Pass, Fail("1 prepare-graph jobs after the parent commit, want 0".into())),
        ),
        (
            "not said whether a recorded branch moved",
            moved("4"),
            files(PINS, PINS, UNSEEN, PREPARE),
            base_rows(Pass, Pass, Fail("missing parent_moves_recorded".into())),
        ),
    ] {
        let run = LineageRun {
            name: "r".into(),
            facts: facts.into_iter().map(|(key, value)| (key.into(), value.into())).collect(),
            steps: vec![],
            guidance: vec![],
            ninth: vec![],
            parent_moves: moves,
        };
        let got: Vec<(String, RuleOutcome, String)> = judge_parent_moves(&run)
            .into_iter()
            .map(|v| {
                assert_eq!(v.rule, 11, "{case}");
                assert_eq!(v.line, None, "{case}");
                (v.answer, v.outcome, v.owner)
            })
            .collect();
        let want: Vec<(String, RuleOutcome, String)> =
            want.into_iter().map(|(answer, outcome, owner)| (answer.into(), outcome, owner.into())).collect();
        if got != want {
            failed.push(format!("{case}: got {got:#?}"));
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
