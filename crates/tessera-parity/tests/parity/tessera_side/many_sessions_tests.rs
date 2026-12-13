//! tool/many_sessions.mjs driven through `node` with fakes. A fake ps (PARITY_PS) prints one row, the driver's own
//! (the driver execFiles ps, so `$PPID` is the driver); the init deadline test uses the real ps instead. Ting's side
//! runs FAKE_TING below; the fork's and upstream's run fork_mcp/fake_fork.js behind a small wrapper that also logs
//! CODEGRAPH_NO_DOWNLOAD (the --init tests use INIT_LAUNCHER or HOLDING_LAUNCHER instead). The driver never opens the
//! state dir, it only checks its length and passes it on, so STATE is a short absolute path that need not exist: it
//! keeps the 88-byte check independent of the temp folder's length.
use std::fs::{self, File};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::{alive, mcp_result};
use crate::test_dir::TestDir;

const STATE: &str = "/parity-ms/state";
const QUERY: &str = "where is main";
const FAKE_PS: &str = "#!/bin/sh\necho \"$PPID 1 $PPID 1000 00:01 node many_sessions\"\n";

// Logs one line per call, `|`-separated: physical cwd, HOME, CCTING_STATE_DIR, CODEGRAPH_STATE_DIR, then each
// argument. CODEGRAPH_STATE_DIR is logged so a CODEGRAPH_ name reaching Ting's launch shows: the tests expect it empty.
// Sleeps the seconds in `sleep.<n>` when it exists, then answers the n-th call from `reply.<n>`/`code.<n>`, else
// `reply`/`code`.
const FAKE_TING: &str = r#"#!/bin/sh
d='@DIR@'
n=$(( $(cat "$d/count" 2>/dev/null || echo 0) + 1 ))
echo "$n" > "$d/count"
rec="$(pwd -P)|${HOME-}|${CCTING_STATE_DIR-}|${CODEGRAPH_STATE_DIR-}"
for a in "$@"; do rec="$rec|$a"; done
printf '%s\n' "$rec" >> "$d/log"
[ -f "$d/sleep.$n" ] && sleep "$(cat "$d/sleep.$n")"
r="$d/reply.$n"; [ -f "$r" ] || r="$d/reply"
c="$d/code.$n"; [ -f "$c" ] || c="$d/code"
[ -f "$r" ] && cat "$r"
exit "$(cat "$c" 2>/dev/null || echo 0)"
"#;

const NO_DOWNLOAD_LOG: &str = "require('fs').appendFileSync(process.env.FAKE_LOG + '.nodl', \
    `${process.env.CODEGRAPH_NO_DOWNLOAD ?? '<unset>'}\\n`);\nrequire('./fake_fork.js');\n";

// Upstream's launcher for the --init tests: `init` waits FAKE_INIT_MS and exits 0, anything else is the fake fork.
const INIT_LAUNCHER: &str = "if (process.argv[2] === 'init') setTimeout(() => {}, Number(process.env.FAKE_INIT_MS));\n\
    else require('./fake_fork.js');\n";

// Upstream's launcher for the deadline test, shaped like npm-shim.js: on `init` the node launcher runs a grandchild
// that inherits stdout and stderr. The grandchild is sh, quick to start, so it writes "<launcher pid> <its own pid>"
// to FAKE_PID well inside the deadline, then holds as `sleep 60` under the same pid. The launcher holds too after its
// grandchild ends, so only the deadline kill can end it and the test's launcher-dead check proves that kill.
const HOLDING_LAUNCHER: &str = r#"const { spawnSync } = require('child_process');
if (process.argv[2] === 'init') {
  spawnSync('sh', ['-c', 'echo "$PPID $$" > "$FAKE_PID"; exec sleep 60'], { stdio: 'inherit' });
  setTimeout(() => {}, 60000);
}
else require('./fake_fork.js');
"#;

struct Run {
    code: i32,
    stderr: String,
    out: Value,
}

fn executable(dir: &TestDir, rel: &str, text: &str) {
    dir.write(rel, text);
    fs::set_permissions(dir.path.join(rel), fs::Permissions::from_mode(0o755)).unwrap();
}

/// A folder with `corpus/`, `home/`, the fake ps and the fake TESSERA_BIN at `fake/tessera`.
fn new_dir(label: &str) -> TestDir {
    let dir = TestDir::new(label);
    fs::create_dir_all(dir.path.join("corpus")).unwrap();
    fs::create_dir_all(dir.path.join("home")).unwrap();
    executable(&dir, "ps", FAKE_PS);
    let fake = dir.path.join("fake").display().to_string();
    executable(&dir, "fake/tessera", &FAKE_TING.replace("@DIR@", &fake));
    dir
}

fn path_of(dir: &TestDir, rel: &str) -> String {
    dir.path.join(rel).display().to_string()
}

/// Runs the driver for `side` with `sessions` sessions, small timings and `extra` arguments; `env` comes after the
/// defaults, so it overrides them. A 60 s hang guard fails the test instead of hanging the suite.
fn drive(dir: &TestDir, side: &str, sessions: &str, extra: &[&str], env: &[(&str, String)]) -> Run {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool/many_sessions.mjs");
    let (corpus, out) = (path_of(dir, "corpus"), path_of(dir, "out.json"));
    let mut child = Command::new("node")
        .arg(&tool)
        .args(["--side", side, "--sessions", sessions, "--corpus", &corpus, "--query", QUERY, "--out", &out])
        .args(["--interval-ms", "20", "--settle-ms", "40", "--poll-ms", "20", "--deadline-s", "30"])
        .args(extra)
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap())
        .env("PARITY_PS", path_of(dir, "ps"))
        .env("PARITY_HOME", path_of(dir, "home"))
        .env("PARITY_STATE", STATE)
        .env("TESSERA_BIN", path_of(dir, "fake/tessera"))
        .envs(env.iter().map(|(k, v)| (k, v)))
        .current_dir(&dir.path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(File::create(dir.path.join("stderr")).unwrap())
        .spawn()
        .expect("node runs the driver");
    let end = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if Instant::now() >= end {
            let _ = child.kill();
            let _ = child.wait();
            panic!("many_sessions {side} still running after the 60 s hang guard");
        }
        thread::sleep(Duration::from_millis(20));
    };
    let out = fs::read_to_string(&out).map_or(Value::Null, |text| serde_json::from_str(&text).unwrap());
    Run { code: status.code().unwrap_or(-1), stderr: dir.read("stderr"), out }
}

/// The fake TESSERA_BIN's log, one line per call.
fn ting_calls(dir: &TestDir) -> Vec<String> {
    let log = fs::read_to_string(dir.path.join("fake/log")).unwrap_or_default();
    log.lines().map(str::to_string).collect()
}

/// The line FAKE_TING logs for a session call of `tool` in this folder's corpus.
fn session_line(dir: &TestDir, tool: &str) -> String {
    let real = dir.path.join("corpus").canonicalize().unwrap().display().to_string();
    let corpus = path_of(dir, "corpus");
    let home = path_of(dir, "home");
    format!(
        "{real}|{home}|{STATE}||botlink|call|{tool}|{{\"projectPath\":\"{corpus}\",\"query\":\"{QUERY}\"}}|--http"
    )
}

/// `(index, tool, answered, attempts)` per result, in index order.
fn results(run: &Run) -> Vec<(u64, String, bool, u64)> {
    let mut rows: Vec<_> = run.out["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            let tool = r["tool"].as_str().unwrap().to_string();
            (r["index"].as_u64().unwrap(), tool, r["answered"].as_bool().unwrap(), r["attempts"].as_u64().unwrap())
        })
        .collect();
    rows.sort();
    rows
}

fn ting_sessions_each_call_explore_over_http_in_the_corpus() {
    let dir = new_dir("ms-t");
    dir.write("fake/reply", &mcp_result("main is in src/main.rs", false));
    let run = drive(&dir, "ting", "3", &[], &[]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(ting_calls(&dir), vec![session_line(&dir, "explore"); 3]);
    let want: Vec<_> = (0..3).map(|i| (i, "explore".to_string(), true, 1)).collect();
    assert_eq!(results(&run), want);
}

/// One Ting session whose first call gets `reply` with exit `code`, every later call a real answer.
fn first_reply_then_answer(label: &str, reply: &str, code: &str) -> (TestDir, Run) {
    let dir = new_dir(label);
    dir.write("fake/reply.1", reply);
    dir.write("fake/code.1", code);
    dir.write("fake/reply", &mcp_result("main is in src/main.rs", false));
    let run = drive(&dir, "ting", "1", &[], &[]);
    (dir, run)
}

fn ting_takes_an_unknown_tool_answer_as_final() {
    let reply = r#"tool error: {"code":-32602,"message":"Unknown tool: explore"}"#;
    let (dir, run) = first_reply_then_answer("ms-f", reply, "1");
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert_eq!(ting_calls(&dir), vec![session_line(&dir, "explore")]);
    assert_eq!(results(&run), vec![(0, "explore".to_string(), false, 1)]);
}

fn ting_retries_while_the_index_is_building() {
    let note = mcp_result("Ting is building the index for /x. It is not ready yet.", false);
    let (_dir, run) = first_reply_then_answer("ms-p", &note, "0");
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert_eq!(results(&run), vec![(0, "explore".to_string(), true, 2)]);
    assert_eq!(run.out["results"][0]["answerHead"], "main is in src/main.rs");
}

fn fork_and_upstream_sessions_are_kept_alive_stdio_launchers() {
    // (side, variable naming the install, launcher path below it, CODEGRAPH_NO_DOWNLOAD each launch saw)
    let rows = [
        ("fork", "PARITY_FORK", "dist/bin/codegraph.js", "<unset>"),
        ("upstream", "PARITY_UPSTREAM", "node_modules/@colbymchenry/codegraph/npm-shim.js", "1"),
    ];
    for (side, var, launcher, no_download) in rows {
        let dir = new_dir("ms-s");
        let folder = Path::new("install").join(launcher).parent().unwrap().display().to_string();
        dir.write(&format!("{folder}/package.json"), "{\"type\":\"commonjs\"}");
        dir.write(&format!("{folder}/fake_fork.js"), include_str!("../fork_mcp/fake_fork.js"));
        dir.write(&format!("install/{launcher}"), NO_DOWNLOAD_LOG);
        let env = [(var, path_of(&dir, "install")), ("FAKE_LOG", path_of(&dir, "fake.log"))];
        let run = drive(&dir, side, "2", &[], &env);
        assert_eq!(run.code, 0, "{side}: {}", run.stderr);
        let real = dir.path.join("corpus").canonicalize().unwrap().display().to_string();
        let launches: Vec<(String, Value, String)> = dir
            .read("fake.log")
            .lines()
            .map(|line| {
                let v: Value = serde_json::from_str(line).unwrap();
                (v["cwd"].as_str().unwrap().to_string(), v["argv"].clone(), v["state"].as_str().unwrap().to_string())
            })
            .collect();
        let want = (real, serde_json::json!(["serve", "--mcp"]), STATE.to_string());
        assert_eq!(launches, vec![want.clone(), want], "{side}");
        assert_eq!(dir.read("fake.log.nodl"), format!("{no_download}\n{no_download}\n"), "{side}");
        let want: Vec<_> = (0..2).map(|i| (i, "codegraph_explore".to_string(), true, 1)).collect();
        assert_eq!(results(&run), want, "{side}");
    }
}

fn refusals_exit_2_naming_what_is_wrong() {
    let long_state = format!("/{}", "s".repeat(88));
    // (label, PARITY_STATE, a folder made in the corpus, what stderr names: None for the long state)
    let rows = [("long state", long_state.as_str(), None), ("warm corpus", STATE, Some(".ccting"))];
    for (label, state, made) in rows {
        let dir = new_dir("ms-r");
        let named = match made {
            Some(index) => {
                fs::create_dir_all(dir.path.join("corpus").join(index)).unwrap();
                path_of(&dir, &format!("corpus/{index}"))
            }
            None => long_state.clone(),
        };
        let run = drive(&dir, "ting", "1", &[], &[("PARITY_STATE", state.to_string())]);
        assert_eq!(run.code, 2, "{label}: {}", run.stderr);
        assert!(run.stderr.contains(&named), "{label}: stderr does not name {named}: {}", run.stderr);
        assert_eq!(ting_calls(&dir), Vec::<String>::new(), "{label}");
    }
}

fn init_runs_once_in_the_corpus_before_any_session() {
    let dir = new_dir("ms-i");
    dir.write("fake/reply", &mcp_result("main is in src/main.rs", false));
    let run = drive(&dir, "ting", "2", &["--init"], &[]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let real = dir.path.join("corpus").canonicalize().unwrap().display().to_string();
    let init = format!("{real}|{}|{STATE}||init|-y|.", path_of(&dir, "home"));
    let session = session_line(&dir, "explore");
    assert_eq!(ting_calls(&dir), vec![init, session.clone(), session]);
    assert!(run.out["initMs"].is_u64(), "{}", run.out);
}

fn timings_count_cold_index_from_the_run_start() {
    let dir = new_dir("ms-a");
    dir.write("fake/sleep.1", "1");
    dir.write("fake/reply", &mcp_result("main is in src/main.rs", false));
    let run = drive(&dir, "ting", "1", &[], &[]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let r = &run.out["results"][0];
    let (first, at) = (r["firstAnswerMs"].as_u64().unwrap(), r["answeredAtMs"].as_u64().unwrap());
    assert!(first >= 1000, "the fake slept 1 s before answering: {r}");
    assert!(at >= first, "{r}");
    let cold = &run.out["coldIndexMs"];
    assert_eq!([&cold["min"], &cold["median"], &cold["max"]], [&r["answeredAtMs"]; 3], "{cold}");
    assert!(run.out["settledAtMs"].as_u64().unwrap() >= at, "{}", run.out);
    assert_eq!(run.out["intervalMs"], 20);
}

/// An upstream install with `launcher` as its npm-shim.js, `init_ms` as FAKE_INIT_MS; returns the environment that
/// points the driver at it.
fn upstream_with_init(dir: &TestDir, launcher: &str, init_ms: &str) -> [(&'static str, String); 3] {
    let folder = Path::new("install/node_modules/@colbymchenry/codegraph");
    dir.write(&folder.join("package.json").display().to_string(), "{\"type\":\"commonjs\"}");
    dir.write(&folder.join("fake_fork.js").display().to_string(), include_str!("../fork_mcp/fake_fork.js"));
    dir.write(&folder.join("npm-shim.js").display().to_string(), launcher);
    [
        ("PARITY_UPSTREAM", path_of(dir, "install")),
        ("FAKE_LOG", path_of(dir, "fake.log")),
        ("FAKE_INIT_MS", init_ms.to_string()),
    ]
}

fn upstream_cold_index_includes_init_and_first_answer_does_not() {
    let dir = new_dir("ms-b");
    let env = upstream_with_init(&dir, INIT_LAUNCHER, "1000");
    let run = drive(&dir, "upstream", "1", &["--init"], &env);
    assert_eq!(run.code, 0, "{}", run.stderr);
    let init = run.out["initMs"].as_u64().unwrap();
    assert!(init >= 1000, "init waited 1 s: {}", run.out);
    assert!(run.out["coldIndexMs"]["min"].as_u64().unwrap() >= init, "{}", run.out);
    for r in run.out["results"].as_array().unwrap() {
        let (first, at) = (r["firstAnswerMs"].as_u64().unwrap(), r["answeredAtMs"].as_u64().unwrap());
        assert!(first + 900 < at, "the answer is timed from after init: {r}");
    }
}

fn a_session_that_never_answers_fails_the_run_and_still_writes_the_record() {
    let dir = new_dir("ms-c");
    dir.write("fake/reply", &mcp_result("Ting is building the index for /x. It is not ready yet.", false));
    let run = drive(&dir, "ting", "1", &["--deadline-s", "1"], &[]);
    assert_eq!(run.code, 1, "{}", run.stderr);
    let r = &run.out["results"][0];
    assert_eq!((&r["answered"], &r["firstAnswerMs"]), (&Value::Bool(false), &Value::Null), "{r}");
    assert_eq!(run.out["coldIndexMs"], Value::Null);
}

#[test]
fn an_init_past_the_deadline_exits_1_and_kills_the_launchers_descendants() {
    let dir = new_dir("ms-d");
    let [upstream, log, _] = upstream_with_init(&dir, HOLDING_LAUNCHER, "0");
    // The real ps, so the driver sees the launcher's grandchild.
    let env = [upstream, log, ("FAKE_PID", path_of(&dir, "pids")), ("PARITY_PS", "/bin/ps".to_string())];
    let run = drive(&dir, "upstream", "1", &["--init", "--deadline-s", "5"], &env);
    assert_eq!(run.code, 1, "{}", run.stderr);
    assert!(run.stderr.contains("init did not finish within 5 s"), "{}", run.stderr);
    let pids = fs::read_to_string(dir.path.join("pids"))
        .expect("the launcher had not started its grandchild before the deadline");
    let pids: Vec<u32> = pids.split_whitespace().map(|p| p.parse().unwrap()).collect();
    let [launcher, grandchild] = pids[..] else { panic!("FAKE_PID holds two pids: {pids:?}") };
    for (who, pid) in [("launcher", launcher), ("launcher's grandchild", grandchild)] {
        // SIGKILL lands a moment after kill() returns: wait for the death, bounded.
        let end = Instant::now() + Duration::from_secs(10);
        while alive(pid) {
            assert!(Instant::now() < end, "the {who} {pid} is still running 10 s after the deadline kill");
            thread::sleep(Duration::from_millis(20));
        }
    }
}

case_table! {
    ting_sessions_each_call_explore_over_http_in_the_corpus,
    ting_takes_an_unknown_tool_answer_as_final,
    ting_retries_while_the_index_is_building,
    fork_and_upstream_sessions_are_kept_alive_stdio_launchers,
    refusals_exit_2_naming_what_is_wrong,
    init_runs_once_in_the_corpus_before_any_session,
    timings_count_cold_index_from_the_run_start,
    upstream_cold_index_includes_init_and_first_answer_does_not,
    a_session_that_never_answers_fails_the_run_and_still_writes_the_record,
}
