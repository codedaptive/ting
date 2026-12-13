//! tool/rss_sample.mjs driven through `node` with a fake ps (PARITY_PS): call 1 prints rows A (sessions running),
//! later calls print rows B (sessions gone, daemons settled). With `--run-ms 0` the run phase holds only the first
//! sample, so the peak is A and the settled reading is B. Expected figures are summed by hand from the rows below.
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

const MATCH: &str = "--match /R/fork --match /R/bin/ccting --match /R/up";

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn fake_ps(dir: &TestDir) -> PathBuf {
    dir.write("ps/rows.a", ROWS_A);
    dir.write("ps/rows.b", ROWS_B);
    let bin = dir.path.join("ps/ps");
    fs::write(
        &bin,
        FAKE_PS.replace("@DIR@", &dir.path.join("ps").display().to_string()),
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    bin
}

/// Runs `node tool/rss_sample.mjs <args>` (split on whitespace) with PARITY_PS set to the fake, under a 60 s hang guard.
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
    ];
    for (name, args) in cases {
        let run = rss_sample(&TestDir::new("rss-usage"), args);
        assert_eq!(run.code, 2, "{name}: {}", run.stderr);
    }
}

fn missing_driver_row_exits_1_naming_the_pid() {
    let args = format!("{MATCH} --driver-pid 9999 --interval-ms 10 --run-ms 0 --settle-ms 0");
    let run = rss_sample(&TestDir::new("rss-no-driver"), &args);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(run.stderr.contains("9999"), "{}", run.stderr);
}

case_table! {
    classifies_rows_and_reads_peak_and_settled,
    records_interval_and_settled_time,
    usage_errors_exit_2,
    missing_driver_row_exits_1_naming_the_pid,
}
