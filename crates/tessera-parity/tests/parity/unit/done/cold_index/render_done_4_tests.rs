use crate::done::cold_index::{render_done_4, ColdIndexRuns, CpuPeak, RunRecord, Side};
use crate::done::RuleOutcome;

fn run(order: u8, side: Side, wall_ms: u64, files: Option<u64>) -> RunRecord {
    RunRecord {
        order, side, exit: 0, wall_ms, cpu_peak: if order == 2 { CpuPeak::NotMeasured("no server.pid in the state dir".into()) } else { CpuPeak::Measured { user_s: "60.12".into(), sys_s: "5.03".into(), peak_bytes: 734003200 } },
        load_start: "30.12 28.40 25.01".into(), load_end: "29.50 28.33 25.10".into(), files, nodes: Some(5400),
        edges: None,
    }
}

fn zut_render_done_4() {
    let ran = ColdIndexRuns::Ran(vec![
        run(1, Side::Fork, 41670, Some(1200)),
        run(2, Side::Tessera, 39500, Some(1200)),
        run(3, Side::Tessera, 40005, None),
        run(4, Side::Fork, 40007, Some(1200)),
    ]);
    let runs_text = "done-4 run 1 fork: exit 0, wall 41.670 s, user 60.12 s, sys 5.03 s, peak 734003200 bytes, \
                     load 30.12 28.40 25.01 -> 29.50 28.33 25.10, files 1200, nodes 5400, edges -\n\
                     done-4 run 2 tessera: exit 0, wall 39.500 s, CPU and peak not measured: no server.pid in the state dir, \
                     load 30.12 28.40 25.01 -> 29.50 28.33 25.10, files 1200, nodes 5400, edges -\n\
                     done-4 run 3 tessera: exit 0, wall 40.005 s, user 60.12 s, sys 5.03 s, peak 734003200 bytes, \
                     load 30.12 28.40 25.01 -> 29.50 28.33 25.10, files -, nodes 5400, edges -\n\
                     done-4 run 4 fork: exit 0, wall 40.007 s, user 60.12 s, sys 5.03 s, peak 734003200 bytes, \
                     load 30.12 28.40 25.01 -> 29.50 28.33 25.10, files 1200, nodes 5400, edges -\n\
                     done-4 wall: tessera 79.505 s, fork 81.677 s\n\
                     done-4 fork settings: CODEGRAPH_TELEMETRY=0 DO_NOT_TRACK=1 CODEGRAPH_NO_UPDATE_CHECK=1 \
                     (telemetry, Do Not Track and the update check off, the fork's one non-default; \
                     Tessera reads none of them)\n\
                     done-4 CPU and peak: fork: user and sys CPU and ru_maxrss of the init tree (/usr/bin/time -l); tessera: user and sys CPU of client, server and builder with their reaped children, peak the max lifetime footprint of client, server, builder\n";
    for (case, runs, outcome, want) in [
        ("ran, PASS", &ran, RuleOutcome::Pass,
            format!("{runs_text}done-4 cold index: PASS\ndone-4: judged 4 runs, 1 PASS, 0 FAIL, 0 NOT RUN\n")),
        ("ran, FAIL", &ran, RuleOutcome::Fail("run 3 tessera: files count not read".into()),
            format!("{runs_text}done-4 cold index: FAIL: run 3 tessera: files count not read\n\
                     done-4: judged 4 runs, 0 PASS, 1 FAIL, 0 NOT RUN\n")),
        ("not run", &ColdIndexRuns::NotRun("not on macOS".into()), RuleOutcome::NotRun("not on macOS".into()),
            "done-4 cold index: NOT RUN: not on macOS\ndone-4: judged 0 runs, 0 PASS, 0 FAIL, 1 NOT RUN\n".to_string()),
    ] {
        assert_eq!(render_done_4(runs, &outcome), want, "{case}");
    }
}

case_table! {
    zut_render_done_4,
}
