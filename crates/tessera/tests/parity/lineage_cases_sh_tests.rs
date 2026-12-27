// codechi:test zit
use std::fs;
use std::path::Path;
use std::process::Command;
use crate::test_dir::TestDir;

const SETUP: &str = r#"
set -e
mkdir -p "$ROOT/clone/parity-lineage" "$ROOT/out" "$ROOT/state"
git -C "$ROOT/clone" init -q
git -C "$ROOT/clone" checkout -q -b parent
git -C "$ROOT/clone" -c user.name=test -c user.email=test@localhost -c commit.gpgsign=false commit -q --allow-empty -m initial
git -C "$ROOT/clone" worktree add -q -b child "$ROOT/child"
mkdir -p "$ROOT/child/parity-lineage"
git -C "$ROOT/clone" config ccvcslib.trunk parent
"#;
const SCRIPT: &str = r#"
. "$PARITY_DIR/bin/lib.sh" || exit 9
for source in "$PARITY_DIR"/scenarios/lineage/*.sh; do
  [ "${source##*/}" = run-shape.sh ] || . "$source"
done
clone="$ROOT/clone"; out="$ROOT/out"; facts="$ROOT/facts"; PARITY_STATE="$ROOT/state"
: >"$facts"
broke() { echo "broke: $*" >&2; exit 1; }
commit() { git -C "$1" -c user.name=test -c user.email=test@localhost -c commit.gpgsign=false commit -q -m "$2"; }
tool() {
  case "$1:$3" in
    cli:status) printf '%s\n' "$STATUS" ;;
    cli:query) printf '%s\n' '{"results":[]}' ;;
    jobs:) printf '%s' "$BEFORE"; [ ! -f "$clone/parity-lineage/ParentMoves.swift" ] || printf '%s' "$AFTER" ;;
    *) return 1 ;;
  esac
}
parent_moves "$ROOT/child" "$clone" parent
"#;

#[test]
fn parent_moves_records_registry_and_waits_for_new_canonical_job() {
    let graph = r#"{"indexState":[{"folder":"parent","graph":"g1"}]}"#;
    let no_graph = r#"{"indexState":[{"folder":"parent"}]}"#;
    let rows = [
        ("new end", graph, "", "end prepare-graph ROOT ok\n", "yes", false),
        ("missing", graph, "", "", "yes", true),
        ("old end", graph, "end prepare-graph ROOT ok\n", "", "yes", true),
        ("other root", graph, "", "end prepare-graph /elsewhere/.git ok\n", "yes", true),
        ("start only", graph, "", "start prepare-graph ROOT\n", "yes", true),
        ("config only", no_graph, "", "", "no", false),
    ];
    let mut failed = Vec::new();
    for (name, status, before, after, recorded, waiting) in rows {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("parent-moves");
            let setup = Command::new("sh").args(["-c", SETUP]).env_clear()
                .env("PATH", std::env::var("PATH").unwrap_or_default()).env("HOME", &dir.path)
                .env("ROOT", &dir.path).output().unwrap();
            assert!(setup.status.success(), "{name}: {}", String::from_utf8_lossy(&setup.stderr));
            let root = fs::canonicalize(dir.path.join("clone/.git")).unwrap();
            let out = Command::new("sh").args(["-c", SCRIPT]).env_clear()
                .env("PATH", std::env::var("PATH").unwrap_or_default()).env("HOME", &dir.path)
                .env("ROOT", &dir.path).env("STATUS", status)
                .env("BEFORE", before.replace("ROOT", root.to_str().unwrap()))
                .env("AFTER", after.replace("ROOT", root.to_str().unwrap()))
                .env("PARITY_DIR", Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"))
                .env("PARITY_WORK", dir.path.join("work")).env("PARITY_LINEAGE_MOVE_S", "0")
                .output().unwrap();
            assert_eq!(out.status.code(), Some(0), "{name}: {}", String::from_utf8_lossy(&out.stderr));
            let facts = dir.read("facts");
            let recorded_actual = facts.lines().find_map(|line| line.strip_prefix("parent_moves_recorded\t"));
            assert_eq!(recorded_actual, Some(recorded), "{name}: {facts}");
            let wait = facts.lines().find_map(|line| line.strip_prefix("parent_moves_wait\t"));
            if waiting {
                assert!(wait.is_some_and(|value| value.contains("not run in time") && !value.contains("never queued")), "{name}: {facts}");
            } else {
                assert_eq!(wait, None, "{name}: {facts}");
            }
        }).is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
