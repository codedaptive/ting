// codechi:test rit
use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::test_dir::TestDir;

const FAKE_PS: &str = r#"#!/bin/sh
d='@DIR@'
n=$(( $(cat "$d/count" 2>/dev/null || echo 0) + 1 ))
echo "$n" > "$d/count"
case "$1" in *E*) cat "$d/rows.env"; exit ;; esac
if [ "$n" = 1 ]; then cat "$d/rows.a"; else cat "$d/rows.b"; fi
"#;

// pid ppid pgid rss etime command. The driver is 4242 in group 4242.
const ROWS_A: &str = "\
 4242     1  4242  50000 00:10 node /R/tool/many_sessions.mjs /R/fork
 5001  4242  4242  40000 00:09 node /R/fork/dist/bin/codegraph.js serve --mcp
 5002  4242  4242  41000 00:09 node /R/fork/dist/bin/codegraph.js serve --mcp
 5003  4242  4242  42000 00:09 /R/up/codegraph-darwin-arm64/node /R/up/dist/bin/codegraph.js serve --mcp
 6001  5001  6001 300000 00:08 node /R/fork/dist/bin/codegraph.js serve --mcp
 6002  6001  6001 500000 00:07 node /R/fork/dist/extensions/host/builder/main.js
 7001  4242  4242   8000 00:05 /R/bin/ccting botlink call explore {} --http
 8001     1  8001 120000 01:00 /R/bin/ccting serve --mcp
 8002  8001  8001 200000 00:30 /R/bin/ccting builder
 9001     1  9001  99999 02:00 node /elsewhere/x.js
not a ps row
";

const ROWS_B: &str = "\
 4242     1  4242  50000 00:12 node /R/tool/many_sessions.mjs /R/fork
 6001     1  6001 250000 00:10 node /R/fork/dist/bin/codegraph.js serve --mcp
 8001     1  8001 100000 01:02 /R/bin/ccting serve --mcp
 9001     1  9001  99999 02:02 node /elsewhere/x.js
";

const ROWS_ENV: &str = "\
 4242     1  4242  50000 00:12 sh /R/run-shape.sh PATH=/bin
 8001     1  8001 100000 01:02 /R/bin/ccting serve --mcp PATH=/bin CCTING_STATE_DIR=/S/state TOKEN=hidden
 8002  8001  8001  20000 00:30 /R/bin/ccting builder TOKEN=hidden CCTING_STATE_DIR=/S/state
 8003     1  8003 300000 01:02 /R/bin/ccting serve --mcp CCTING_STATE_DIR=/S/other PATH=/bin
 8004     1  8004 400000 01:02 /R/bin/ccting serve --mcp CCTING_STATE_DIR=/S/state2 PATH=/bin
 8005     1  8005 500000 01:02 /R/bin/ccting serve --mcp
 8006  4242  4242 600000 00:01 node /R/tool/tessera_run.mjs TESSERA_BIN=/R/bin/ccting CCTING_STATE_DIR=/S/state
";

const MATCH: &str = "--match /R/fork --match /R/bin/ccting --match /R/up";

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn fake_ps(dir: &TestDir) -> PathBuf {
    dir.write("ps/rows.a", ROWS_A);
    dir.write("ps/rows.b", ROWS_B);
    dir.write("ps/rows.env", ROWS_ENV);
    let bin = dir.path.join("ps/ps");
    fs::write(
        &bin,
        FAKE_PS.replace("@DIR@", &dir.path.join("ps").display().to_string()),
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    bin
}

fn rss_sample(dir: &TestDir, args: &str) -> Run {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool/rss_sample.mjs");
    let (out, err) = (dir.path.join("stdout"), dir.path.join("stderr"));
    let mut child = Command::new("node")
        .arg(&tool)
        .args(args.split_whitespace())
        .env("PARITY_PS", fake_ps(dir))
        .current_dir(&dir.path)
        .stdin(Stdio::null())
        .stdout(File::create(&out).unwrap())
        .stderr(File::create(&err).unwrap())
        .spawn()
        .expect("node runs the sampler");
    let end = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= end {
            let _ = child.kill();
            let _ = child.wait();
            panic!("rss_sample {args:?} still running after the 60 s hang guard");
        }
        thread::sleep(Duration::from_millis(20));
    };
    Run {
        code: status.code().unwrap_or(-1),
        stdout: dir.read("stdout"),
        stderr: dir.read("stderr"),
    }
}

fn sampled(label: &str) -> Value {
    let args = format!("{MATCH} --driver-pid 4242 --interval-ms 10 --run-ms 0 --settle-ms 60");
    let run = rss_sample(&TestDir::new(label), &args);
    assert_eq!(run.code, 0, "{}", run.stderr);
    serde_json::from_str(&run.stdout).unwrap()
}

/// `(count, rssKb)` per kind, in the order node, client, server, builder.
fn kinds(reading: &Value) -> Vec<(u64, u64)> {
    let k = |kind: &str| &reading["byKind"][kind];
    ["node", "client", "server", "builder"]
        .map(|kind| {
            (
                k(kind)["count"].as_u64().unwrap(),
                k(kind)["rssKb"].as_u64().unwrap(),
            )
        })
        .to_vec()
}

#[test]
fn classifies_rows_and_reads_peak_and_settled() {
    let out = sampled("rss-classify");
    let summary = &out["summary"];
    let (peak, settled) = (&summary["peak"], &summary["settled"]);
    let pids: Vec<(u64, &str)> = peak["processes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["pid"].as_u64().unwrap(), p["kind"].as_str().unwrap()))
        .collect();
    let expected = [
        (5001, "node"),
        (5002, "node"),
        (5003, "node"),
        (6001, "server"),
        (6002, "builder"),
        (7001, "client"),
        (8001, "server"),
        (8002, "builder"),
    ];
    assert_eq!(pids, expected);
    let cases = [
        (
            "peak",
            peak,
            "run",
            8,
            1_251_000,
            [(3, 123_000), (1, 8_000), (2, 420_000), (2, 700_000)],
        ),
        (
            "settled",
            settled,
            "settled",
            2,
            350_000,
            [(0, 0), (0, 0), (2, 350_000), (0, 0)],
        ),
    ];
    for (name, reading, phase, count, total, by_kind) in cases {
        assert_eq!(reading["phase"], phase, "{name}");
        assert_eq!(reading["count"], count, "{name}");
        assert_eq!(reading["totalRssKb"], total, "{name}");
        assert_eq!(kinds(reading), by_kind, "{name}");
    }
    let max = ["node", "client", "server", "builder"]
        .map(|k| summary["maxCountByKind"][k].as_u64().unwrap());
    assert_eq!(max, [3, 1, 2, 2]);
}

#[test]
fn records_interval_and_settled_time() {
    let out = sampled("rss-times");
    assert_eq!(
        (&out["intervalMs"], &out["summary"]["intervalMs"]),
        (&Value::from(10), &Value::from(10))
    );
    let settled_at = out["settledAtMs"].as_u64().unwrap();
    assert!(settled_at > 0, "{out}");
    assert_eq!(out["summary"]["settled"]["atMs"], settled_at);
}

#[test]
fn stop_file_mode_writes_the_samples_and_prints_the_peak() {
    let cases = [
        ("every process of the binary", "", "1251000\n", &[5001, 5002, 5003, 6001, 6002, 7001, 8001, 8002][..]),
        ("only the run's state dir", "--state-dir /S/state", "120000\n", &[8001, 8002][..]),
    ];
    for (name, extra, printed, pids) in cases {
        let dir = TestDir::new("rss-stop-file");
        dir.write("stop", "");
        let args = format!("{MATCH} {extra} --driver-pid 4242 --interval-ms 10 --stop stop --out out.json");
        let run = rss_sample(&dir, &args);
        assert_eq!(run.code, 0, "{name}: {}", run.stderr);
        assert_eq!(run.stdout, printed, "{name}");
        let text = dir.read("out.json");
        assert!(!text.contains("hidden"), "{name}: the environment is written: {text}");
        let out: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(out["intervalMs"], 10, "{name}");
        assert_eq!(out["samples"].as_array().unwrap().len(), 2, "{name}: one sample at start, one at stop");
        let counted: Vec<u64> = out["summary"]["peak"]["processes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["pid"].as_u64().unwrap())
            .collect();
        assert_eq!(counted, pids, "{name}");
    }
}

#[test]
fn usage_errors_exit_2() {
    let cases = [
        (
            "no match",
            "--driver-pid 4242 --interval-ms 10 --run-ms 0 --settle-ms 0",
        ),
        (
            "zero interval",
            "--match /R --driver-pid 4242 --interval-ms 0 --run-ms 0 --settle-ms 0",
        ),
        (
            "bad pid",
            "--match /R --driver-pid x --interval-ms 10 --run-ms 0 --settle-ms 0",
        ),
        (
            "unknown option",
            "--match /R --driver-pid 4242 --interval-ms 10 --run-ms 0 --settle-ms 0 --bogus",
        ),
        ("no mode", "--match /R --driver-pid 4242 --interval-ms 10"),
        (
            "both modes",
            "--match /R --driver-pid 4242 --interval-ms 10 --run-ms 0 --settle-ms 0 --stop s --out o",
        ),
        ("stop without out", "--match /R --driver-pid 4242 --interval-ms 10 --stop s"),
        ("run without settle", "--match /R --driver-pid 4242 --interval-ms 10 --run-ms 0"),
    ];
    for (name, args) in cases {
        let run = rss_sample(&TestDir::new("rss-usage"), args);
        assert_eq!(run.code, 2, "{name}: {}", run.stderr);
        assert!(run.stderr.contains("usage: rss_sample.mjs"), "{name}: {}", run.stderr);
    }
}

#[test]
fn missing_driver_row_exits_1_naming_the_pid() {
    let args = format!("{MATCH} --driver-pid 9999 --interval-ms 10 --run-ms 0 --settle-ms 0");
    let run = rss_sample(&TestDir::new("rss-no-driver"), &args);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(run.stderr.contains("9999"), "{}", run.stderr);
}
