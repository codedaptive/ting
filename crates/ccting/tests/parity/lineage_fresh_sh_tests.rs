// codechi:test zit
use crate::test_dir::TestDir;
use std::path::Path;
use std::process::Command;

const SCRIPT: &str = r#"
set -e
. "$PARITY_DIR/bin/lib.sh"
for source in "$PARITY_DIR"/scenarios/lineage/*.sh; do
  [ "${source##*/}" = run-shape.sh ] || . "$source"
done
clone="$ROOT/clone"; deep="$clone"; run_dir="$ROOT/run"; out="$ROOT/out"; facts="$ROOT/facts"; label=3
mkdir -p "$clone" "$run_dir/levels" "$out"
: >"$facts"
git -C "$clone" init -q
git -C "$clone" checkout -q -b lineage-request
git -C "$clone" -c user.name=test -c user.email=test@localhost -c commit.gpgsign=false commit -q --allow-empty -m initial
git -C "$clone" branch --list >"$ROOT/branches-before"
git -C "$clone" worktree list --porcelain >"$ROOT/worktrees-before"
broke() { fresh_abandon; exit 1; }
case "$1" in
  none) broke ;;
  *) fresh_compare() {
       git -C "$clone" config branch.lineage-fresh.ccvcslibParent "$fresh_parent"
       [ "$MODE" != broken ] || broke
       st_seq=4; st_peak=7; st_samples=3
     }
     fresh_worktree
     printf '%s %s %s\n' "$st_seq" "$st_peak" "$st_samples" ;;
esac
"#;

#[test]
fn fresh_worktree_cleans_up_and_preserves_caller_state() {
    let rows = [
        ("success", 0, "4 7 3\n", "fresh_removed\tyes\n"),
        ("broken", 1, "", ""),
        ("none", 1, "", ""),
    ];
    let mut failed = Vec::new();
    for (mode, code, stdout, facts) in rows {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("lineage-fresh");
            let out = Command::new("sh")
                .args(["-c", SCRIPT, "sh", mode])
                .env_clear()
                .env("PATH", std::env::var("PATH").unwrap_or_default())
                .env("HOME", &dir.path)
                .env("ROOT", &dir.path)
                .env("MODE", mode)
                .env(
                    "PARITY_DIR",
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"),
                )
                .env("PARITY_WORK", dir.path.join("work"))
                .output()
                .unwrap();
            let diag = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(code), "{mode}: {diag}");
            assert_eq!(
                String::from_utf8_lossy(&out.stdout),
                stdout,
                "{mode}: {diag}"
            );
            assert_eq!(dir.read("facts"), facts, "{mode}");
            let git = |args: &[&str]| {
                Command::new("git")
                    .arg("-C")
                    .arg(dir.path.join("clone"))
                    .args(args)
                    .env_clear()
                    .env("PATH", std::env::var("PATH").unwrap_or_default())
                    .env("HOME", &dir.path)
                    .output()
                    .unwrap()
            };
            let branches = git(&["branch", "--list"]);
            assert!(branches.status.success(), "{mode}");
            assert_eq!(
                String::from_utf8_lossy(&branches.stdout),
                dir.read("branches-before"),
                "{mode}"
            );
            let worktrees = git(&["worktree", "list", "--porcelain"]);
            assert!(worktrees.status.success(), "{mode}");
            assert_eq!(
                String::from_utf8_lossy(&worktrees.stdout),
                dir.read("worktrees-before"),
                "{mode}"
            );
            let config = git(&["config", "--get", "branch.lineage-fresh.ccvcslibParent"]);
            assert_eq!(config.status.code(), Some(1), "{mode}");
            assert!(!dir.path.join("run/levels/3-fresh").exists(), "{mode}");
        })
        .is_err()
        {
            failed.push(mode);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn fresh_query_failure_is_recorded_and_the_level_runs() {
    let rows = [("query exit 1", "1"), ("answer not JSON", "0 not JSON")];
    let mut failed = Vec::new();
    for (name, exit) in rows {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("lineage-fresh-query-failure");
            dir.write("state/builder.log", "");
            dir.write("facts", "");
            let script = r#"
. "$PARITY_DIR/bin/lib.sh"
for source in "$PARITY_DIR"/scenarios/lineage/*.sh; do
  [ "${source##*/}" = run-shape.sh ] || . "$source"
done
facts="$ROOT/facts"; fresh_out="$ROOT/fresh"; fresh_root="$ROOT/tree"; label=3; fresh_level=4
broke() { fact "$facts" broke "$*"; exit 1; }
tool() {
  if [ "$MODE" = 'query exit 1' ]; then echo 'query failed' >&2; return 1; fi
  echo 'not JSON'
}
compare_level() { echo "compare_level $1" >"$ROOT/compared"; }
fresh_wait
compare_level "$fresh_level"
"#;
            let out = Command::new("sh")
                .args(["-c", script])
                .env_clear()
                .env("PATH", std::env::var("PATH").unwrap_or_default())
                .env("ROOT", &dir.path)
                .env("MODE", name)
                .env("PARITY_STATE", dir.path.join("state"))
                .env("PARITY_WORK", dir.path.join("work"))
                .env("PARITY_LINEAGE_READY_S", "5")
                .env("PARITY_DIR", Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"))
                .output().unwrap();
            assert_eq!(out.status.code(), Some(0), "{name}: {}", String::from_utf8_lossy(&out.stderr));
            let facts = dir.read("facts");
            for line in [format!("fresh_first_call_exit\t{exit}"), format!("fresh_ready_exit\t{exit}"), format!("fresh_status\tnot taken: query exit {exit}")] {
                assert!(facts.lines().any(|actual| actual == line), "{name}: missing {line}: {facts}");
            }
            assert!(!facts.lines().any(|line| line.starts_with("seconds_fresh_ready\t") || line.starts_with("broke\t")), "{name}: {facts}");
            assert!(!dir.path.join("fresh/ready.txt").exists(), "{name}");
            assert!(dir.path.join("fresh/probe.txt").is_file(), "{name}");
            assert_eq!(dir.read("compared"), "compare_level 4\n", "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn head_fresh_status_failure_is_recorded_and_queries_run() {
    let rows = ["status exit 1"];
    let mut failed = Vec::new();
    for name in rows {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("lineage-head-status-failure");
            dir.write("facts", "");
            let script = r#"
set -e
. "$PARITY_DIR/bin/lib.sh"
. "$PARITY_DIR/scenarios/lineage/level_compare.sh"
run_dir="$ROOT/run"; out="$ROOT/out"; facts="$ROOT/facts"; layout=plain
mkdir -p "$ROOT/repo" "$run_dir/views" "$out"
git -C "$ROOT/repo" init -q
git -C "$ROOT/repo" -c user.name=test -c user.email=test@localhost -c commit.gpgsign=false commit -q --allow-empty -m initial
git clone -q "$ROOT/repo" "$run_dir/views/level-4"
broke() { fact "$facts" broke "$*"; exit 1; }
level_root() { lv_root="$ROOT/repo"; }
make_view() { :; }
time_stage() { :; }
queries() { echo queries >"$ROOT/queries"; }
storage_step() { :; }
size() { :; }
tool() { [ "$1" != call ]; }
compare_level 4
"#;
            let out = Command::new("sh")
                .args(["-c", script])
                .env_clear()
                .env("PATH", std::env::var("PATH").unwrap_or_default())
                .env("HOME", &dir.path)
                .env("ROOT", &dir.path)
                .env("PARITY_WORK", dir.path.join("work"))
                .env("PARITY_DIR", Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"))
                .output().unwrap();
            assert_eq!(out.status.code(), Some(0), "{name}: {}", String::from_utf8_lossy(&out.stderr));
            let facts = dir.read("facts");
            assert!(facts.lines().any(|line| line == "head_status_level_4\texit 1, answer in level-4/fresh-status.txt"), "{name}: {facts}");
            assert!(!facts.lines().any(|line| line.starts_with("broke\t")), "{name}: {facts}");
            assert!(dir.path.join("out/level-4/fresh-status.txt").is_file(), "{name}");
            assert_eq!(dir.read("queries"), "queries\n", "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn fresh_wait_reads_jobs_across_a_rotation() {
    let rows = ["rotated log", "new log"];
    let mut failed = Vec::new();
    for name in rows {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("lineage-fresh-rotation");
            dir.write("state/builder.log", "2026-12-24T09:59:58.000Z job start sync /old/one\n2026-12-24T09:59:59.000Z job start sync /old/two\n");
            dir.write("fresh/probe.txt", "ready\n");
            dir.write("facts", "");
            let script = r#"
set -e
. "$PARITY_DIR/bin/lib.sh"
for source in "$PARITY_DIR"/scenarios/lineage/*.sh; do
  [ "${source##*/}" = run-shape.sh ] || . "$source"
done
facts="$ROOT/facts"; fresh_out="$ROOT/fresh"
broke() { echo "$*" >&2; exit 1; }
fresh_ready() {
  mv "$PARITY_STATE/builder.log" "$PARITY_STATE/builder.log.1"
  if [ "$MODE" = 'rotated log' ]; then target="$PARITY_STATE/builder.log.1"
  else target="$PARITY_STATE/builder.log"
  fi
  printf '%s\n' '2026-12-24T10:00:05.000Z job start sync /r/levels/3-fresh' >>"$target"
}
fresh_wait
"#;
            let out = Command::new("sh")
                .args(["-c", script])
                .env_clear()
                .env("PATH", std::env::var("PATH").unwrap_or_default())
                .env("ROOT", &dir.path)
                .env("MODE", name)
                .env("PARITY_STATE", dir.path.join("state"))
                .env("PARITY_WORK", dir.path.join("work"))
                .env(
                    "PARITY_DIR",
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"),
                )
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(0), "{name}: {}", String::from_utf8_lossy(&out.stderr));
            assert_eq!(dir.read("fresh/builder.log"), "2026-12-24T10:00:05.000Z job start sync /r/levels/3-fresh\n", "{name}");
            let facts = dir.read("facts");
            let jobs: Vec<_> = facts.lines().filter(|line| line.starts_with("fresh_job\t")).collect();
            assert_eq!(jobs, ["fresh_job\t2026-12-24T10:00:05.000Z job start sync /r/levels/3-fresh"], "{name}");
        })
        .is_err()
        {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
