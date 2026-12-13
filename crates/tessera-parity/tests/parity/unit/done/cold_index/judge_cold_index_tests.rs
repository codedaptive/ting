use crate::done::cold_index::{judge_cold_index, CpuPeak, RunRecord, Side};
use crate::done::RuleOutcome;

/// A run with only the judged fields set: exit, wall and files.
fn run(order: u8, side: Side, exit: i32, wall_ms: u64, files: Option<u64>) -> RunRecord {
    RunRecord {
        order, side, exit, wall_ms, cpu_peak: CpuPeak::Measured { user_s: "1.00".into(), sys_s: "0.10".into(), peak_bytes: 1 },
        load_start: "1.00 1.00 1.00".into(), load_end: "1.00 1.00 1.00".into(), files, nodes: Some(5), edges: Some(7),
    }
}

/// Runs 1 to 4 (fork, tessera, tessera, fork) as (exit, wall_ms, files) each.
fn four(runs: [(i32, u64, Option<u64>); 4]) -> Vec<RunRecord> {
    let sides = [Side::Fork, Side::Tessera, Side::Tessera, Side::Fork];
    runs.iter().zip(sides).zip(1..).map(|((&(exit, wall, files), side), order)| run(order, side, exit, wall, files)).collect()
}

fn zut_judge_cold_index() {
    let fail = |why: &str| RuleOutcome::Fail(why.to_string());
    let ok = Some(1200);
    for (case, runs, want) in [
        ("tessera faster", four([(0, 41000, ok), (0, 30000, ok), (0, 31000, ok), (0, 40000, ok)]), RuleOutcome::Pass),
        ("equal totals", four([(0, 40000, ok), (0, 39000, ok), (0, 41000, ok), (0, 40000, ok)]), RuleOutcome::Pass),
        ("tessera slower", four([(0, 40000, ok), (0, 45000, ok), (0, 42610, ok), (0, 41000, ok)]),
            fail("tessera's total wall 87.610 s is more than the fork's 81.000 s")),
        ("an exit and slower", four([(0, 40000, ok), (137, 45000, ok), (0, 42610, ok), (0, 41000, ok)]),
            fail("run 2 tessera exited 137; tessera's total wall 87.610 s is more than the fork's 81.000 s")),
        ("a fork exit", four([(0, 40000, ok), (0, 30000, ok), (0, 31000, ok), (1, 41000, ok)]),
            fail("run 4 fork exited 1")),
        ("files not read", four([(0, 41000, None), (0, 30000, ok), (0, 31000, None), (0, 40000, ok)]),
            fail("run 1 fork: files count not read; run 3 tessera: files count not read")),
        ("files differ", four([(0, 41000, Some(1200)), (0, 30000, Some(1199)), (0, 31000, Some(1200)), (0, 40000, Some(1201))]),
            fail("files count differs: fork 1200/1201, tessera 1199/1200")),
    ] {
        assert_eq!(judge_cold_index(&runs), want, "{case}");
    }
}

case_table! {
    zut_judge_cold_index,
}
