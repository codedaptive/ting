use crate::done::cold_index::{read_run_records, ColdIndexRuns, CpuPeak, RunRecord, Side};

const RUN_1: &str = "run\t1\tfork\t0\t41.67\t60.12\t5.03\t734003200\t30.12 28.40 25.01\t29.50 28.33 25.10\t1200\t5400\t9100\t-";
const RUN_2: &str = "run\t2\ttessera\t0\t39.5\t50.01\t4.00\t512000000\t29.50 28.33 25.10\t28.00 27.90 25.00\t1200\t5410\t9120\t-";
const RUN_3: &str = "run\t3\ttessera\t137\t2\t-\t-\t-\t28.00 27.90 25.00\t27.10 27.00 24.90\t-\t-\t-\tnot measured: no server.pid in the state dir";
const RUN_4: &str = "run\t4\tfork\t0\t40.007\t59.80\t5.10\t730000000\t27.10 27.00 24.90\t26.00 26.50 24.80\t1200\t5400\t9100\t-";

#[allow(clippy::too_many_arguments)]
fn record(order: u8, side: Side, exit: i32, wall_ms: u64, cpu_peak: CpuPeak, load: (&str, &str),
          counts: (Option<u64>, Option<u64>, Option<u64>)) -> RunRecord {
    RunRecord {
        order, side, exit, wall_ms, cpu_peak,
        load_start: load.0.into(), load_end: load.1.into(), files: counts.0, nodes: counts.1, edges: counts.2,
    }
}

fn zut_read_run_records() {
    let valid = format!("# done-4 run records\n{RUN_1}\n\n{RUN_2}\n{RUN_3}\n{RUN_4}\n");
    let want = ColdIndexRuns::Ran(vec![
        record(1, Side::Fork, 0, 41670, CpuPeak::Measured { user_s: "60.12".into(), sys_s: "5.03".into(), peak_bytes: 734003200 }, ("30.12 28.40 25.01", "29.50 28.33 25.10"),
               (Some(1200), Some(5400), Some(9100))),
        record(2, Side::Tessera, 0, 39500, CpuPeak::Measured { user_s: "50.01".into(), sys_s: "4.00".into(), peak_bytes: 512000000 }, ("29.50 28.33 25.10", "28.00 27.90 25.00"),
               (Some(1200), Some(5410), Some(9120))),
        record(3, Side::Tessera, 137, 2000, CpuPeak::NotMeasured("no server.pid in the state dir".into()), ("28.00 27.90 25.00", "27.10 27.00 24.90"),
               (None, None, None)),
        record(4, Side::Fork, 0, 40007, CpuPeak::Measured { user_s: "59.80".into(), sys_s: "5.10".into(), peak_bytes: 730000000 }, ("27.10 27.00 24.90", "26.00 26.50 24.80"),
               (Some(1200), Some(5400), Some(9100))),
    ]);
    assert_eq!(read_run_records(&valid), Ok(want), "a valid four-run file");
    assert_eq!(
        read_run_records("# off macOS\nnot-run\tnot on macOS\n"),
        Ok(ColdIndexRuns::NotRun("not on macOS".into())),
        "a not-run file"
    );

    let short_run = "run\t2\ttessera\t0\t39.5";
    let bad_side = RUN_2.replace("tessera", "tesera");
    let bad_wall = RUN_2.replace("39.5", "41.6789");
    let fork_2 = RUN_2.replace("tessera", "fork");
    for (case, text, line) in [
        ("13 fields", format!("{}\n", RUN_1.rsplit_once('\t').unwrap().0), "line 1"),
        ("bad cpu peak flag", format!("{}\tgarbage\n", RUN_1.rsplit_once('\t').unwrap().0), "line 1"),
        ("measured missing user", format!("{}\n", RUN_1.replace("\t60.12\t", "\t-\t")), "line 1"),
        ("not measured with peak", format!("{RUN_1}\n{RUN_2}\n{}\n", RUN_3.replace("\t-\t-\t-\t28.00", "\t-\t-\t1024\t28.00")), "line 3"),
        ("wrong field count", format!("{RUN_1}\n{short_run}\n"), "line 2"),
        ("bad side", format!("{RUN_1}\n\n{bad_side}\n"), "line 3"),
        ("wrong interleave", format!("{RUN_1}\n{fork_2}\n{RUN_3}\n{RUN_4}\n"), "line 2"),
        ("three runs", format!("{RUN_1}\n{RUN_2}\n{RUN_3}\n"), "line 4"),
        ("five runs", format!("{RUN_1}\n{RUN_2}\n{RUN_3}\n{RUN_4}\n{RUN_4}\n"), "line 5"),
        ("not-run beside runs", format!("{RUN_1}\nnot-run\toff macOS\n"), "line 2"),
        ("a run after not-run", format!("not-run\toff macOS\n{RUN_1}\n"), "line 2"),
        ("bad wall", format!("{RUN_1}\n{bad_wall}\n"), "line 2"),
        ("unknown record", "walk\t1\n".to_string(), "line 1"),
        ("empty file", String::new(), "line 1"),
    ] {
        let err = read_run_records(&text).expect_err(case);
        assert!(err.contains(line), "{case}: {err}");
    }
}

case_table! {
    zut_read_run_records,
}
