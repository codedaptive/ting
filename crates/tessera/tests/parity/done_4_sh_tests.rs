// codechi:test rit
//! bin/done-4.sh, the Done 4 drive, on macOS: four interleaved cold indexes (fork, tessera, tessera, fork), each
//! written as one run record (done/cold_index/read_run_records.rs has the schema), each side with its own settings
//! and the caller's other CODEGRAPH_*, CCTING_* and TESSERA_* variables kept out of the indexing command, then
//! The fork is a fake codegraph.js that prints both summary lines and records its environment;
//! Tessera is an ad-hoc signed copy of the stripped /usr/bin/env (macOS kills an unsigned copy of a platform binary
//! that execs), so `TESSERA_BIN init -y .` runs FAKE_INIT from PATH, which records its environment, prints nothing and
//! starts no server, so its CPU and peak are recorded as `not measured`. The caller sets CODETEAM_SESSION, which
//! Tessera must not see; each fake also records the ccting off switch its HOME holds, which only Tessera's runs get.
//! The drive runs only on macOS, so the whole file is macOS only; a `uname` shim stands in for another system.
#![cfg(target_os = "macos")]
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::cleanup::{base_env, build_sandbox, is_alive, run_sh_in, set_var, FORK_COMMIT};
use crate::done::cold_index::{read_run_records, ColdIndexRuns, CpuPeak, Side};
use crate::test_dir::TestDir;

const FAKE_FORK: &str = r#"const fs = require('fs');
const names = Object.keys(process.env).filter((k) => /^(CODEGRAPH|CCTING|TESSERA)_/.test(k)).sort();
const lines = [`HOME=${process.env.HOME}`, ...names.map((k) => `${k}=${process.env[k]}`)];
fs.writeFileSync(`${process.env.FAKE_DIR}/fork-env-${process.pid}`, lines.join('\n') + '\n');
if (fs.existsSync(`${process.env.HOME}/.config`)) fs.writeFileSync(`${process.env.FAKE_DIR}/fork-config-${process.pid}`, '');
if (process.env.FAKE_FORK_SIGNAL) process.kill(process.pid, 'SIGKILL');
if (process.env.FAKE_FORK_CHILD) {
  const c = require('child_process').spawn('sleep', ['600'], {detached: true, stdio: 'inherit'});
  fs.writeFileSync(`${process.env.FAKE_DIR}/child-${c.pid}`, '');
  c.unref();
}
console.log('◆  Indexed 3 files');
console.log('●  1,234 nodes, 56 edges in 1s');
"#;

/// Tessera's `init`, run by the /usr/bin/env copy: writes HOME and its CODEGRAPH_*, CCTING_*, TESSERA_*,
/// XDG_CONFIG_HOME and CODETEAM_SESSION variables to `$FAKE_DIR/tessera-env-<pid>`, in the fake fork's format (it
/// records CODEGRAPH_* so a CODEGRAPH_ name reaching Tessera's launch shows), and copies its HOME's ccting
/// config.toml, when there is one, to `$FAKE_DIR/tessera-config-<pid>`.
const FAKE_INIT: &str = "#!/bin/sh\n{ echo \"HOME=$HOME\"; env | grep -E '^(CODEGRAPH|CCTING|TESSERA)_|^(XDG_CONFIG_HOME|CODETEAM_SESSION)=' \
                         | LC_ALL=C sort; } >\"$FAKE_DIR/tessera-env-$$\"\n\
                         [ ! -f \"$HOME/.config/ccting/config.toml\" ] || cp \"$HOME/.config/ccting/config.toml\" \
                         \"$FAKE_DIR/tessera-config-$$\"\n";

/// What a row's drive leaves behind.
enum Then {
    Stopped,
    /// Off macOS: the one not-run record and the Rust step, no run folders.
    NotRun,
    /// The four runs and the Rust step; the exit recorded for the fork runs.
    Ran(i32),
}

struct Row {
    name: &'static str,
    args: &'static [&'static str],
    /// Variables set for the drive.
    vars: &'static [&'static str],
    /// Variables removed from the drive's environment.
    unset: &'static [&'static str],
    /// An executable sh script put first on PATH: its name and body.
    shim: Option<(&'static str, &'static str)>,
    root_exists: bool,
    /// Run from the sandbox root with PARITY_WORK and TESSERA_BIN relative to it.
    relative: bool,
    code: i32,
    then: Then,
}

const ROW: Row = Row {
    name: "",
    args: &[],
    vars: &[],
    unset: &[],
    shim: None,
    root_exists: false,
    relative: false,
    code: 0,
    then: Then::Ran(0),
};

#[test]
fn done_4_sh_drives_four_interleaved_cold_indexes_or_refuses() {
    let rows = [
        Row { name: "a full drive", ..ROW },
        Row { name: "the fork killed by a signal", vars: &["FAKE_FORK_SIGNAL"], then: Then::Ran(137), ..ROW },
        Row { name: "judged FAIL", vars: &["FAKE_JUDGED_FAIL"], code: 4, ..ROW },
        Row { name: "judged NOT RUN", vars: &["FAKE_NOT_RUN"], code: 6, ..ROW },
        Row {
            name: "off macOS",
            vars: &["FAKE_NOT_RUN"],
            unset: &["TESSERA_BIN"],
            shim: Some(("uname", "#!/bin/sh\necho Linux\n")),
            code: 6,
            then: Then::NotRun,
            ..ROW
        },
        Row { name: "relative PARITY_WORK and TESSERA_BIN", relative: true, ..ROW },
        Row {
            name: "prepare-corpus fails with 3",
            shim: Some(("git", "#!/bin/sh\nexit 3\n")),
            code: 1,
            then: Then::Stopped,
            ..ROW
        },
        Row { name: "the fork leaves a child holding its output", vars: &["FAKE_FORK_CHILD"], ..ROW },
        Row { name: "an argument", args: &["--work"], code: 2, then: Then::Stopped, ..ROW },
        Row { name: "the run root exists", root_exists: true, code: 2, then: Then::Stopped, ..ROW },
    ];
    // Each row runs and reports on its own; the test fails after the last, naming every failed row.
    let failed: Vec<&str> = rows
        .iter()
        .filter(|row| std::panic::catch_unwind(|| check_row(row)).is_err())
        .map(|row| row.name)
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

/// Runs the drive for `row` in a fresh sandbox and checks what it left.
fn check_row(row: &Row) {
    let name = row.name;
    let root = TestDir::new("done-4-sh");
    let corpus = build_sandbox(&root.path, &[]);
    let work = root.path.join("work");
    fs::create_dir_all(work.join("fork/dist/bin")).unwrap();
    fs::write(work.join("fork/.parity-built"), FORK_COMMIT).unwrap();
    fs::write(work.join("fork/dist/bin/codegraph.js"), FAKE_FORK).unwrap();
    fs::copy("/usr/bin/env", root.path.join("tessera-env")).unwrap();
    let signed = std::process::Command::new("codesign").args(["-f", "-s", "-"]).arg(root.path.join("tessera-env")).output().unwrap();
    assert!(signed.status.success(), "{name}: codesign: {}", String::from_utf8_lossy(&signed.stderr));
    if row.root_exists {
        fs::create_dir_all(work.join("runs/done-4")).unwrap();
    }
    let env = drive_env(row, &root.path, &corpus);
    let cwd = if row.relative { root.path.as_path() } else { Path::new(".") };
    let out = run_sh_in(&root.path.join("crates/tessera/tests/parity/bin/done-4.sh"), row.args, &env, cwd);
    let children = kill_children(&root.path);
    assert_eq!(out.code, row.code, "{name}: {}{}", out.stdout, out.stderr);
    const MAKE_CALL: &str = "zone-test-one ZONE_TEST_ONE_FLAGS= ZONE_JOB_WAIT=0 DIR=crates/tessera/tests/parity/done/cold_index/run_done_4.rs GROUP=integration CLASS=dev CARGO_TEST_ARGS=done::cold_index::run_done_4::entry::harness_done_4 -- --ignored --exact --nocapture\n";
    let make = root.path.join("make.log");
    let fork_exit = match row.then {
        Then::Stopped => {
            assert!(!make.exists(), "{name}: the Rust step ran");
            assert!(!work.join("done-4").exists(), "{name}: the evidence folder was made");
            assert_eq!(work.join("runs").exists(), row.root_exists, "{name}: work/runs");
            return;
        }
        Then::NotRun => {
            assert_eq!(
                fs::read_to_string(work.join("done-4/runs.tsv")).unwrap(),
                "not-run\tdone-4 runs on macOS only (MISSION item 10): this machine is Linux\n",
                "{name}"
            );
            assert_eq!(fs::read_to_string(&make).unwrap(), MAKE_CALL, "{name}");
            assert!(!work.join("runs").exists(), "{name}: work/runs");
            return;
        }
        Then::Ran(fork_exit) => fork_exit,
    };
    assert!(out.stdout.contains("done-4: judged"), "{name}: {}", out.stdout);
    assert_eq!(fs::read_to_string(&make).unwrap(), MAKE_CALL, "{name}");
    assert!(!work.join("runs/done-4/run-1").exists(), "{name}: run-1 was not cleaned");
    assert_records(name, &work, fork_exit);
    // A relative PARITY_WORK is made absolute from the drive's working directory, its physical path.
    let base = if row.relative { fs::canonicalize(&work).unwrap() } else { work.clone() };
    assert_side_env(name, &root.path, &base, Side::Fork);
    assert_side_env(name, &root.path, &base, Side::Tessera);
    assert_off_switch(name, &root.path);
    if row.vars.contains(&"FAKE_FORK_CHILD") {
        assert_eq!(children, [true, true], "{name}: each fork run's child alive when the drive returns");
    }
}

/// The drive's environment for `row`: the sandbox's, TESSERA_BIN, FAKE_INIT first on PATH and four variables the
/// drive must keep out, then the row's own.
fn drive_env(row: &Row, root: &Path, corpus: &str) -> Vec<(String, String)> {
    let mut env = base_env(root, corpus);
    let bin = if row.relative { "tessera-env".to_string() } else { root.join("tessera-env").display().to_string() };
    set_var(&mut env, "TESSERA_BIN", &bin);
    if row.relative {
        set_var(&mut env, "PARITY_WORK", "work");
    }
    // Tessera's own sandbox sets the CCTING_ name, so the drive must keep it out; the CODEGRAPH_ name is a caller
    // variable neither side's indexing command may see.
    set_var(&mut env, "CCTING_BUILDER_EXIT_GRACE_MS", "0");
    set_var(&mut env, "CODEGRAPH_BUILDER_EXIT_GRACE_MS", "0");
    set_var(&mut env, "TESSERA_PROBE", "1");
    set_var(&mut env, "CODETEAM_SESSION", "leak");
    for var in row.vars {
        set_var(&mut env, var, "1");
    }
    env.retain(|(k, _)| !row.unset.contains(&k.as_str()));
    let dir = root.join("shim-bin");
    fs::create_dir_all(&dir).unwrap();
    for (shim, body) in row.shim.into_iter().chain([("init", FAKE_INIT)]) {
        fs::write(dir.join(shim), body).unwrap();
        fs::set_permissions(dir.join(shim), fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = env.iter().find(|(k, _)| k == "PATH").map(|(_, v)| v.clone()).unwrap_or_default();
    set_var(&mut env, "PATH", &format!("{}:{path}", dir.display()));
    env
}

fn kill_children(root: &Path) -> Vec<bool> {
    let mut alive = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let file = entry.unwrap().file_name().to_string_lossy().into_owned();
        if let Some(pid) = file.strip_prefix("child-") {
            alive.push(is_alive(pid.parse().unwrap()));
            std::process::Command::new("kill").arg(pid).status().unwrap();
        }
    }
    alive
}

fn assert_records(row: &str, work: &Path, fork_exit: i32) {
    let text = fs::read_to_string(work.join("done-4/runs.tsv")).unwrap();
    assert!(text.lines().any(|line| line == "# CPU and peak: fork: user and sys CPU and ru_maxrss of the init tree (/usr/bin/time -l); tessera: user and sys CPU of client, server and builder with their reaped children, peak the max lifetime footprint of client, server, builder"), "{row}: {text}");
    let Ok(ColdIndexRuns::Ran(runs)) = read_run_records(&text) else { panic!("{row}: {text}") };
    assert_eq!(runs.len(), 4, "{row}: {text}");
    // A fork killed before it printed has no counts to read.
    let fork_counts = if fork_exit == 0 { [Some(3), Some(1234), Some(56)] } else { [None; 3] };
    let expected = [
        (1, Side::Fork, fork_exit, fork_counts),
        (2, Side::Tessera, 0, [None; 3]),
        (3, Side::Tessera, 0, [None; 3]),
        (4, Side::Fork, fork_exit, fork_counts),
    ];
    for (run, (order, side, exit, counts)) in runs.iter().zip(expected) {
        assert_eq!((run.order, run.side, run.exit), (order, side, exit), "{row}: {run:?}");
        assert_eq!([run.files, run.nodes, run.edges], counts, "{row}: {run:?}");
        let name = if side == Side::Fork { "fork" } else { "tessera" };
        let time = fs::read_to_string(work.join(format!("done-4/run-{order}-{name}/time.txt"))).unwrap();
        if side == Side::Fork {
            let (user_s, sys_s, peak_bytes) = time_measures(&time);
            assert_eq!(run.cpu_peak, CpuPeak::Measured { user_s, sys_s, peak_bytes }, "{row}: run {order}: {time}");
        } else {
            assert_eq!(run.cpu_peak, CpuPeak::NotMeasured("no server.pid in the state dir".into()), "{row}: run {order}");
        }
    }
}

/// User and sys CPU seconds and the peak RSS in a /usr/bin/time -l output: the line `<real> real <user> user <sys>
/// sys` and the first token of the `maximum resident set size` line.
fn time_measures(time: &str) -> (String, String, u64) {
    let cpu = time
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>())
        .find(|t| t.len() == 6 && t[1] == "real" && t[3] == "user" && t[5] == "sys")
        .unwrap();
    let rss = time.lines().find(|l| l.contains("maximum resident set size")).unwrap();
    (cpu[2].to_string(), cpu[4].to_string(), rss.split_whitespace().next().unwrap().parse().unwrap())
}

/// The side's two runs saw only that side's settings among the CODEGRAPH_*, CCTING_* and TESSERA_* variables both
/// fakes record, each run its own HOME and state dir under `work`: the fork's runs 1 and 4 under CODEGRAPH_ names,
/// Tessera's runs 2 and 3 under CCTING_ names and no CODEGRAPH_ name, with XDG_CONFIG_HOME at their HOME's .config
/// and no CODETEAM_SESSION.
fn assert_side_env(row: &str, root: &Path, work: &Path, side: Side) {
    let (prefix, expected, state_keys, runs): (_, &[&str], &[&str], _) = match side {
        Side::Fork => (
            "fork-env-",
            &["HOME", "CODEGRAPH_NO_UPDATE_CHECK", "CODEGRAPH_STATE_DIR", "CODEGRAPH_TELEMETRY"],
            &["CODEGRAPH_STATE_DIR="],
            ["run-1", "run-4"],
        ),
        Side::Tessera => (
            "tessera-env-",
            &["HOME", "CCTING_NO_UPDATE_CHECK", "CCTING_STATE_DIR", "CCTING_TELEMETRY", "XDG_CONFIG_HOME"],
            &["CCTING_STATE_DIR="],
            ["run-2", "run-3"],
        ),
    };
    let mut homes = Vec::new();
    let mut states = Vec::new();
    for entry in fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if !path.file_name().unwrap().to_string_lossy().starts_with(prefix) {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let names: Vec<&str> = text.lines().filter_map(|l| l.split_once('=')).map(|(k, _)| k).collect();
        assert_eq!(names, expected, "{row}: {text}");
        let value = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)).unwrap().to_string();
        homes.push(value("HOME="));
        if side == Side::Tessera {
            assert_eq!(value("XDG_CONFIG_HOME="), format!("{}/.config", value("HOME=")), "{row}: {text}");
        }
        states.extend(state_keys.iter().map(|key| value(key)));
    }
    homes.sort();
    states.sort();
    let at = |run: &str, leaf: &str| work.join(format!("runs/done-4/{run}/{leaf}")).display().to_string();
    let mut expected_states: Vec<String> =
        runs.iter().flat_map(|run| state_keys.iter().map(move |_| at(run, "state"))).collect();
    expected_states.sort();
    assert_eq!(homes, runs.map(|run| at(run, "home")), "{row}");
    assert_eq!(states, expected_states, "{row}");
}

/// Each Tessera run's HOME held .config/ccting/config.toml with exactly `savings_line = false` (server spec rules 27
/// and 30); no fork run's HOME held a .config.
fn assert_off_switch(row: &str, root: &Path) {
    let named = |prefix: &str| -> Vec<String> {
        let mut files: Vec<_> = fs::read_dir(root).unwrap().map(|e| e.unwrap().path()).collect();
        files.retain(|path| path.file_name().unwrap().to_string_lossy().starts_with(prefix));
        files.iter().map(|path| fs::read_to_string(path).unwrap()).collect()
    };
    assert_eq!(named("tessera-config-"), ["savings_line = false\n"; 2], "{row}: Tessera's off switch");
    assert_eq!(named("fork-config-").len(), 0, "{row}: a fork HOME held a .config");
}

// Reap test processes even if an assertion fails.
struct TestChild(std::process::Child);

impl Drop for TestChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[derive(Clone, Copy)]
enum MeasureSetup {
    ClientPeak,
    ProcessPeak,
    NoServer,
    NoBuilder,
    InvalidServer,
    InvalidBuilder,
    WatchMissing,
    WatchEmpty,
    BuilderRestarted,
    DeadServer,
    DeadBuilder,
    ClientTimeMissing,
}

enum MeasureExpected {
    ClientPeak,
    ProcessPeak,
    NotMeasured(String),
}

struct MeasureRow {
    name: &'static str,
    setup: MeasureSetup,
    expected: MeasureExpected,
}

fn measure_rows(server: u32, builder: u32, dead: u32) -> Vec<MeasureRow> {
    use MeasureExpected::{ClientPeak, NotMeasured, ProcessPeak};
    use MeasureSetup as S;
    let not_measured = |reason: &str| NotMeasured(reason.to_string());
    vec![
        MeasureRow { name: "measured client peak", setup: S::ClientPeak, expected: ClientPeak },
        MeasureRow { name: "measured process peak", setup: S::ProcessPeak, expected: ProcessPeak },
        MeasureRow { name: "no server", setup: S::NoServer, expected: not_measured("no server.pid in the state dir") },
        MeasureRow { name: "no builder", setup: S::NoBuilder, expected: not_measured("no builder.pid in the state dir") },
        MeasureRow { name: "invalid server", setup: S::InvalidServer, expected: not_measured("server.pid has no valid numeric pid") },
        MeasureRow { name: "invalid builder", setup: S::InvalidBuilder, expected: not_measured("builder.pid has no valid numeric pid") },
        MeasureRow { name: "watch missing", setup: S::WatchMissing, expected: not_measured("builder.pid was not seen during the run") },
        MeasureRow { name: "watch empty", setup: S::WatchEmpty, expected: not_measured("builder.pid was not seen during the run") },
        MeasureRow { name: "builder restarted", setup: S::BuilderRestarted, expected: NotMeasured(format!("the builder restarted during the run (builder.pid named {server} first, {builder} now)")) },
        MeasureRow { name: "dead server", setup: S::DeadServer, expected: NotMeasured(format!("proc_pid_rusage failed for the server (pid {dead}): No such process")) },
        MeasureRow { name: "dead builder", setup: S::DeadBuilder, expected: NotMeasured(format!("proc_pid_rusage failed for the builder (pid {dead}): No such process")) },
        MeasureRow { name: "client time missing", setup: S::ClientTimeMissing, expected: not_measured("the client's user, sys or peak memory footprint is not in time.txt") },
    ]
}

fn setup_measure_row(setup: MeasureSetup, state: &Path, server: u32, builder: u32, dead: u32) {
    use MeasureSetup as S;
    let json = |pid| format!("{{\"pid\":{pid},\"serverPid\":{server},\"startTime\":1}}");
    let mut server_file = Some(json(server));
    let mut builder_file = Some(json(builder));
    let mut watch = Some(format!("{builder}\n"));
    let mut time = format!("  1.00 real  1000.00 user  2000.00 sys\n  {}  peak memory footprint\n", 999_999_999_999_u64);
    match setup {
        S::ClientPeak => {}
        S::ProcessPeak => time = "  1.00 real  1000.00 user  2000.00 sys\n  1  peak memory footprint\n".into(),
        S::NoServer => server_file = None,
        S::NoBuilder => builder_file = None,
        S::InvalidServer => server_file = Some("{".into()),
        S::InvalidBuilder => builder_file = Some("{\"pid\":0}".into()),
        S::WatchMissing => watch = None,
        S::WatchEmpty => watch = Some(String::new()),
        S::BuilderRestarted => watch = Some(format!("{server}\n")),
        S::DeadServer => server_file = Some(json(dead)),
        S::DeadBuilder => { builder_file = Some(json(dead)); watch = Some(format!("{dead}\n")); }
        S::ClientTimeMissing => time.clear(),
    }
    fs::create_dir_all(state).unwrap();
    for (name, contents) in [("server.pid", server_file), ("builder.pid", builder_file), ("watch.txt", watch)] {
        if let Some(contents) = contents { fs::write(state.join(name), contents).unwrap(); }
    }
    fs::write(state.join("time.txt"), time).unwrap();
}

fn check_measure_row(row: &MeasureRow, root: &Path, script: &Path, server: u32, builder: u32, dead: u32) {
    let state = root.join(row.name);
    setup_measure_row(row.setup, &state, server, builder, dead);
    let out = std::process::Command::new("python3").arg("-I").arg(script).arg("measure")
        .arg(&state).arg(state.join("time.txt")).arg(state.join("watch.txt")).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}: {}", row.name, String::from_utf8_lossy(&out.stderr));
    let text = String::from_utf8(out.stdout).unwrap();
    match &row.expected {
        MeasureExpected::NotMeasured(why) => assert_eq!(text, format!("-\t-\t-\tnot measured: {why}\n"), "{}", row.name),
        expected => check_measured(row.name, &text, expected),
    }
}

fn check_measured(name: &str, text: &str, expected: &MeasureExpected) {
    let fields: Vec<_> = text.trim_end_matches('\n').split('\t').collect();
    assert_eq!(fields.len(), 4, "{name}: {text}");
    for field in &fields[..2] {
        assert_eq!(field.split_once('.').unwrap().1.len(), 2, "{name}: {text}");
    }
    assert!(fields[0].parse::<f64>().unwrap() >= 1000.50, "{name}: {text}");
    // Neither process is guaranteed to accrue 0.005 seconds of system CPU.
    assert!(fields[1].parse::<f64>().unwrap() >= 2000.0, "{name}: {text}");
    let peak = fields[2].parse::<u64>().unwrap();
    match expected {
        MeasureExpected::ClientPeak => assert_eq!(peak, 999_999_999_999, "{name}: {text}"),
        MeasureExpected::ProcessPeak => assert!(peak >= 200 * 1024 * 1024, "{name}: {text}"),
        MeasureExpected::NotMeasured(_) => unreachable!(),
    }
    assert_eq!(fields[3], "-");
    assert_eq!(text.lines().count(), 1);
}

#[test]
fn done_4_sh_tessera_rusage_measure_and_watch() {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::time::Duration;

    let root = TestDir::new("done-4-rusage");
    build_sandbox(&root.path, &[]);
    let script = root.path.join("crates/tessera/tests/parity/bin/tessera_rusage.py");
    let server = std::process::id();
    let ready = root.path.join("builder-ready");
    // The sleep is the builder's lifetime, not a wait: it must outlive the measure rows and the watch section under
    // load. TestChild's Drop and the kill at the end of the test end it.
    let mut builder = TestChild(Command::new("python3").arg("-I").arg("-c").arg(
        "import resource, sys, time\na = bytearray(200 * 1024 * 1024)\nfor i in range(0, len(a), 4096): a[i] = 1\nwhile resource.getrusage(resource.RUSAGE_SELF).ru_utime < 0.60: pass\nopen(sys.argv[1], 'w').close()\ntime.sleep(600)",
    ).arg(&ready).stderr(Stdio::piped()).spawn().unwrap());
    // No wall-clock bound: the spin ends once the builder has had 0.60 s of CPU, however long a loaded machine takes
    // to give it that, so the wait ends on one of two signals, the ready file or the builder's exit.
    while !ready.exists() {
        if let Some(status) = builder.0.try_wait().unwrap() {
            let mut stderr = String::new();
            builder.0.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
            panic!("builder exited before it became ready: {status}: {stderr}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let builder_pid = builder.0.id();
    let mut dead = Command::new("sleep").arg("30").spawn().unwrap();
    let dead_pid = dead.id();
    dead.kill().unwrap();
    dead.wait().unwrap();

    let rows = measure_rows(server, builder_pid, dead_pid);
    let failed: Vec<_> = rows.iter()
        .filter(|row| std::panic::catch_unwind(|| check_measure_row(row, &root.path, &script, server, builder_pid, dead_pid)).is_err())
        .map(|row| row.name)
        .collect();
    assert!(failed.is_empty(), "failed measure rows: {failed:?}");

    let state = root.path.join("watch-state");
    fs::create_dir_all(&state).unwrap();
    let pid_file = state.join("builder.pid");
    let watch_file = state.join("pids.txt");
    fs::write(&pid_file, format!("{{\"pid\":{server}}}")).unwrap();
    // Like the builder's sleep, a lifetime: killed below once both pids are watched.
    let mut until = TestChild(Command::new("sleep").arg("600").spawn().unwrap());
    let mut watcher = TestChild(Command::new("python3").arg("-I").arg(&script).arg("watch").arg(&state).arg(&watch_file).arg(until.0.id().to_string()).spawn().unwrap());
    let first = format!("{server}\n");
    let both = format!("{server}\n{builder_pid}\n");
    // Waits, with no wall-clock bound, while pids.txt still holds a strict prefix of `expected` and the watcher lives:
    // a watcher that exits fails at once, and one that writes anything else ends the wait at the assert.
    let mut watched = |expected: &str| {
        loop {
            let text = fs::read_to_string(&watch_file).unwrap_or_default();
            if text == expected || !expected.starts_with(&text) {
                break;
            }
            if let Some(status) = watcher.0.try_wait().unwrap() {
                panic!("watch exited before it wrote {expected:?}: {status}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(fs::read_to_string(&watch_file).unwrap_or_default(), expected);
    };
    watched(&first);
    fs::write(&pid_file, format!("{{\"pid\":{builder_pid}}}")).unwrap();
    watched(&both);
    until.0.kill().unwrap();
    until.0.wait().unwrap();
    // The watcher polls until-pid every 0.1 s and exits once it is gone.
    assert!(watcher.0.wait().unwrap().success());
    builder.0.kill().unwrap();
    builder.0.wait().unwrap();
}
