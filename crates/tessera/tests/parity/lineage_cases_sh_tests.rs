// codechi:test zit
use crate::test_dir::TestDir;
use std::fs;
use std::path::Path;
use std::process::Command;

const SETUP: &str = r#"
set -e
mkdir -p "$ROOT/clone/parity-lineage" "$ROOT/out" "$ROOT/state"
git -C "$ROOT/clone" init -q
git -C "$ROOT/clone" checkout -q -b parent
git -C "$ROOT/clone" -c user.name=test -c user.email=test@localhost -c commit.gpgsign=false commit -q --allow-empty -m initial
git -C "$ROOT/clone" worktree add -q -b child "$ROOT/child"
mkdir -p "$ROOT/child/parity-lineage"
git -C "$ROOT/clone" config ccvcslib.trunk parent
printf '%s' "$BEFORE" >"$ROOT/state/builder.log"
[ -z "$OLD" ] || printf '%s' "$OLD" >"$ROOT/state/builder.log.1"
"#;
const SCRIPT: &str = r#"
. "$PARITY_DIR/bin/lib.sh" || exit 9
for source in "$PARITY_DIR"/scenarios/lineage/*.sh; do
  [ "${source##*/}" = run-shape.sh ] || . "$source"
done
clone="$ROOT/clone"; out="$ROOT/out"; facts="$ROOT/facts"; PARITY_STATE="$ROOT/state"
: >"$facts"
broke() { echo "broke: $*" >&2; exit 1; }
commit() {
  git -C "$1" -c user.name=test -c user.email=test@localhost -c commit.gpgsign=false commit -q -m "$2" || return
  case "$ROTATE" in
    before) mv "$PARITY_STATE/builder.log" "$PARITY_STATE/builder.log.1"; printf '%s' "$AFTER" >>"$PARITY_STATE/builder.log" ;;
    after) printf '%s' "$AFTER" >>"$PARITY_STATE/builder.log"; mv "$PARITY_STATE/builder.log" "$PARITY_STATE/builder.log.1" ;;
    none) printf '%s' "$AFTER" >>"$PARITY_STATE/builder.log" ;;
  esac
}
tool() {
  case "$1:$3" in
    cli:status) printf '%s\n' "$STATUS" ;;
    cli:query) printf '%s' "$QUERY_END" >>"$PARITY_STATE/builder.log"; printf '%s\n' '{"results":[]}' ;;
    *) return 1 ;;
  esac
}
parent_moves "$ROOT/child" "$clone" parent
"#;

#[test]
fn parent_moves_records_registry_and_waits_for_new_canonical_job() {
    let graph = r#"{"indexState":[{"folder":"parent","graph":"g1"}]}"#;
    let no_graph = r#"{"indexState":[{"folder":"parent"}]}"#;
    let end = "2026-12-26T10:00:02.000Z job end prepare-graph ROOT ok\n";
    let start_end = concat!(
        "2026-12-26T10:00:01.000Z job start prepare-graph ROOT\n",
        "2026-12-26T10:00:02.000Z job end prepare-graph ROOT ok\n",
    );
    let before = "2026-12-26T10:00:00.000Z job start cold-build /x\n";
    let old = "2026-12-25T10:00:00.000Z job start open /old\n";
    let no_start = "not run in time: no prepare-graph job start for ROOT within 0 seconds";
    let no_end = "not run in time: no prepare-graph job end for ROOT within 0 seconds";
    let rows = [
        ("start then end", graph, "", "", start_end, "", "none", "yes", "waited 1 seconds", "0", "5", Some(None), None, "2026-12-26T10:00:02.000Z ok"),
        ("missing", graph, "", "", "", "", "none", "yes", no_start, "0", "0", None, None, "none"),
        ("old end", graph, "", end, "", "", "none", "yes", no_start, "0", "0", None, None, "none"),
        ("other root", graph, "", "", "2026-12-26T10:00:01.000Z job start prepare-graph /elsewhere/.git\n2026-12-26T10:00:02.000Z job end prepare-graph /elsewhere/.git ok\n", "", "none", "yes", no_start, "0", "0", None, None, "none"),
        ("start only", graph, "", "", "2026-12-26T10:00:01.000Z job start prepare-graph ROOT\n", "", "none", "yes", no_end, "0", "0", Some(None), None, "none"),
        ("config only", no_graph, "", "", "", "", "none", "no", "", "0", "0", None, None, "none"),
        ("asked folder's own end", graph, "", "", "", end, "none", "yes", no_start, "0", "0", None, None, "none"),
        ("end only", graph, "", "", end, "", "none", "yes", no_start, "0", "0", None, None, "none"),
        ("earlier job ends, then the move's job", graph, "", "2026-12-26T10:00:00.000Z job start prepare-graph ROOT\n", "2026-12-26T10:00:01.000Z job end prepare-graph ROOT ok\n2026-12-26T10:00:02.000Z job start prepare-graph ROOT\n2026-12-26T10:00:03.000Z job end prepare-graph ROOT ok\n", "", "none", "yes", "waited 1 seconds", "0", "5", Some(None), None, "2026-12-26T10:00:03.000Z ok"),
        ("start then failed end", graph, "", "", "2026-12-26T10:00:01.000Z job start prepare-graph ROOT\n2026-12-26T10:00:02.000Z job end prepare-graph ROOT failed: disk full\n", "", "none", "yes", "waited 1 seconds", "0", "5", Some(None), None, "2026-12-26T10:00:02.000Z failed: disk full"),
        ("later end after the timeout", graph, "", "", "", start_end, "none", "yes", no_start, "0", "0", None, None, "2026-12-26T10:00:02.000Z ok"),
        ("rotated after the end", graph, old, before, start_end, "", "after", "yes", "waited 1 seconds", "0", "5", Some(None), Some(start_end), "2026-12-26T10:00:02.000Z ok"),
        ("rotated before the end", graph, old, before, start_end, "", "before", "yes", "waited 1 seconds", "0", "5", Some(None), Some(start_end), "2026-12-26T10:00:02.000Z ok"),
        ("start before the mark, end after", graph, "", "2026-12-26T10:00:00.000Z job start prepare-graph ROOT\n", "2026-12-26T10:00:01.000Z job end prepare-graph ROOT ok\n", "", "none", "yes", no_start, "0", "0", None, None, "none"),
        ("long queue, short job", graph, "", "", "2100-01-01T00:00:00.000Z job start prepare-graph ROOT\n2100-01-01T00:00:03.000Z job end prepare-graph ROOT ok\n", "", "none", "yes", "waited 3 seconds", "0", "5", Some(Some(4102444800)), None, "2100-01-01T00:00:03.000Z ok"),
        ("over the deadline from its start", graph, "", "", "2026-12-26T10:00:00.000Z job start prepare-graph ROOT\n2026-12-26T10:00:10.000Z job end prepare-graph ROOT ok\n", "", "none", "yes", "not run in time: prepare-graph job on ROOT ran 10 seconds, over the 5 seconds deadline", "0", "5", Some(None), None, "2026-12-26T10:00:10.000Z ok"),
        ("start that never comes ends at its own bound", graph, "", "", "", "", "none", "yes", "not run in time: no prepare-graph job start for ROOT within 1 seconds", "1", "5", None, None, "none"),
    ];
    let failed = std::thread::scope(|scope| {
        let handles = rows.map(|row| {
            let (name, status, old, before, after, query_end, rotate, recorded, expected_wait, start_s, move_s, expected_queue, evidence, expected_end) =
                row;
            let handle = scope.spawn(move || {
                let dir = TestDir::new("parent-moves");
                let setup = Command::new("sh")
                    .args(["-c", SETUP])
                    .env_clear()
                    .env("PATH", std::env::var("PATH").unwrap_or_default())
                    .env("HOME", &dir.path)
                    .env("ROOT", &dir.path)
                    .env(
                        "BEFORE",
                        before.replace("ROOT", dir.path.join("clone/.git").to_str().unwrap()),
                    )
                    .env("OLD", old)
                    .output()
                    .unwrap();
                assert!(
                    setup.status.success(),
                    "{name}: {}",
                    String::from_utf8_lossy(&setup.stderr)
                );
                let root = fs::canonicalize(dir.path.join("clone/.git")).unwrap();
                dir.write(
                    "state/builder.log",
                    &before.replace("ROOT", root.to_str().unwrap()),
                );
                let before_script = i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()).unwrap();
                let out = Command::new("sh")
                    .args(["-c", SCRIPT])
                    .env_clear()
                    .env("PATH", std::env::var("PATH").unwrap_or_default())
                    .env("HOME", &dir.path)
                    .env("ROOT", &dir.path)
                    .env("STATUS", status)
                    .env("ROTATE", rotate)
                    .env("AFTER", after.replace("ROOT", root.to_str().unwrap()))
                    .env(
                        "QUERY_END",
                        query_end.replace("ROOT", root.to_str().unwrap()),
                    )
                    .env(
                        "PARITY_DIR",
                        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"),
                    )
                    .env("PARITY_WORK", dir.path.join("work"))
                    .env("PARITY_LINEAGE_START_S", start_s)
                    .env("PARITY_LINEAGE_MOVE_S", move_s)
                    .output()
                    .unwrap();
                let after_script = i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()).unwrap();
                assert_eq!(
                    out.status.code(),
                    Some(0),
                    "{name}: {}",
                    String::from_utf8_lossy(&out.stderr)
                );
                let facts = dir.read("facts");
                let root_actual = facts
                    .lines()
                    .find_map(|line| line.strip_prefix("parent_moves_root\t"));
                assert_eq!(root_actual, root.to_str(), "{name}: {facts}");
                let recorded_actual = facts
                    .lines()
                    .find_map(|line| line.strip_prefix("parent_moves_recorded\t"));
                assert_eq!(recorded_actual, Some(recorded), "{name}: {facts}");
                let wait = facts
                    .lines()
                    .find_map(|line| line.strip_prefix("parent_moves_wait\t"));
                let expected_wait = expected_wait.replace("ROOT", &root.display().to_string());
                assert_eq!(wait, (!expected_wait.is_empty()).then_some(expected_wait.as_str()), "{name}: {facts}");
                let queue = facts
                    .lines()
                    .find_map(|line| line.strip_prefix("parent_moves_queue\t"));
                assert_eq!(queue.is_some(), expected_queue.is_some(), "{name}: {facts}");
                if let Some(expected_start) = expected_queue {
                    let seconds = queue.and_then(|value| value.strip_suffix(" seconds")).and_then(|n| n.parse::<i64>().ok());
                    assert!(seconds.is_some(), "{name}: {facts}");
                    if let Some(start_epoch) = expected_start {
                        assert!(seconds.is_some_and(|n| (start_epoch - after_script..=start_epoch - before_script).contains(&n)), "{name}: {facts}");
                    }
                }
                let end_actual = facts
                    .lines()
                    .find_map(|line| line.strip_prefix("parent_moves_end\t"));
                assert_eq!(end_actual, Some(expected_end), "{name}: {facts}");
                if let Some(expected) = evidence {
                    assert_eq!(
                        dir.read("out/parent-moves/builder.log"),
                        expected.replace("ROOT", root.to_str().unwrap()),
                        "{name}"
                    );
                }
            });
            (name, handle)
        });
        handles
            .into_iter()
            .filter_map(|(name, handle)| handle.join().is_err().then_some(name))
            .collect::<Vec<_>>()
    });
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn ask_records_the_level_status_at_the_at_once_ask() {
    const ASK_SCRIPT: &str = r#"
set -e
. "$PARITY_DIR/bin/lib.sh" || exit 9
for source in "$PARITY_DIR"/scenarios/lineage/*.sh; do
  [ "${source##*/}" = run-shape.sh ] || . "$source"
done
deep="$ROOT/deep"; expected="$ROOT/expected"; out="$ROOT/out"; facts="$ROOT/facts"
: >"$facts"
: >"$ROOT/calls"
broke() { echo "broke: $*" >&2; exit 1; }
probe() { target=$1; shift; capture "$target" tool "$@"; }
tool() {
  printf '%s\n' "$*" >>"$ROOT/calls"
  case "$1:$3" in
    cli:status) printf '%s\n' "$STATUS" ;;
    cli:*) printf '%s\n' '{}' ;;
    sync:*|call:*) return 0 ;;
    *) return 1 ;;
  esac
}
ask edit edited parityLineageEdit parityLineage1 parity-lineage/Level0.swift
"#;
    let rows = [
        (
            "pending, pretty-printed",
            "{\n  \"pendingChanges\": {\n    \"added\": 0,\n    \"modified\": 1,\n    \"removed\": 0\n  }\n}",
            r#""pendingChanges":{"added":0,"modified":1,"removed":0}"#,
        ),
        (
            "fresh, compact",
            r#"{"pendingChanges":{"added":0,"modified":0,"removed":0}}"#,
            r#""pendingChanges":{"added":0,"modified":0,"removed":0}"#,
        ),
    ];
    let failed = std::thread::scope(|scope| {
        let handles = rows.map(|(name, status, expected)| {
            let handle = scope.spawn(move || {
                let dir = TestDir::new("ask-at-once");
                let output = Command::new("sh")
                    .args(["-c", ASK_SCRIPT])
                    .env_clear()
                    .env("PATH", std::env::var("PATH").unwrap_or_default())
                    .env("HOME", &dir.path)
                    .env("ROOT", &dir.path)
                    .env("STATUS", status)
                    .env(
                        "PARITY_DIR",
                        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"),
                    )
                    .output()
                    .unwrap();
                assert!(
                    output.status.success(),
                    "{name}: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                let facts = dir.read("facts");
                assert_eq!(
                    facts.lines().find_map(|line| line.strip_prefix("at-once edit/edited\t")),
                    Some(expected),
                    "{name}: {facts}"
                );
                assert!(
                    !facts.lines().any(|line| line.starts_with("at-once edit/edited-fresh\t")),
                    "{name}: {facts}"
                );
                assert!(dir.path.join("out/edit/edited/at-once-status.txt").is_file(), "{name}");
                let calls = dir.read("calls");
                let status_call = format!("cli {} status -j", dir.path.join("deep").display());
                let query_call = format!("cli {} query ", dir.path.join("deep").display());
                let status_pos = calls.lines().position(|line| line == status_call);
                let query_pos = calls.lines().position(|line| line.starts_with(&query_call));
                assert!(
                    matches!((status_pos, query_pos), (Some(status), Some(query)) if status < query),
                    "{name}: {calls}"
                );
            });
            (name, handle)
        });
        handles
            .into_iter()
            .filter_map(|(name, handle)| handle.join().is_err().then_some(name))
            .collect::<Vec<_>>()
    });
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
