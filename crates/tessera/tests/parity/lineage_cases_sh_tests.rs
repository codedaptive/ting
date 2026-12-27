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
    let end = "2026-12-26T10:00:01.000Z job end prepare-graph ROOT ok\n";
    let before = "2026-12-26T10:00:00.000Z job start cold-build /x\n";
    let old = "2026-12-25T10:00:00.000Z job start open /old\n";
    let rows = [
        (
            "new end", graph, "", "", end, "", "none", "yes", false, None,
        ),
        ("missing", graph, "", "", "", "", "none", "yes", true, None),
        ("old end", graph, "", end, "", "", "none", "yes", true, None),
        (
            "other root",
            graph,
            "",
            "",
            "2026-12-26T10:00:01.000Z job end prepare-graph /elsewhere/.git ok\n",
            "",
            "none",
            "yes",
            true,
            None,
        ),
        (
            "start only",
            graph,
            "",
            "",
            "2026-12-26T10:00:01.000Z job start prepare-graph ROOT\n",
            "",
            "none",
            "yes",
            true,
            None,
        ),
        (
            "config only",
            no_graph,
            "",
            "",
            "",
            "",
            "none",
            "no",
            false,
            None,
        ),
        (
            "failed end",
            graph,
            "",
            "",
            "2026-12-26T10:00:01.000Z job end prepare-graph ROOT failed: disk full\n",
            "",
            "none",
            "yes",
            true,
            None,
        ),
        (
            "asked folder's own end",
            graph,
            "",
            "",
            "",
            end,
            "none",
            "yes",
            true,
            None,
        ),
        (
            "rotated after the end",
            graph,
            old,
            before,
            end,
            "",
            "after",
            "yes",
            false,
            Some("2026-12-26T10:00:01.000Z job end prepare-graph ROOT ok\n"),
        ),
        (
            "rotated before the end",
            graph,
            old,
            before,
            end,
            "",
            "before",
            "yes",
            false,
            Some("2026-12-26T10:00:01.000Z job end prepare-graph ROOT ok\n"),
        ),
    ];
    let failed = std::thread::scope(|scope| {
        let handles = rows.map(|row| {
            let (name, status, old, before, after, query_end, rotate, recorded, waiting, evidence) =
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
                    .env("PARITY_LINEAGE_MOVE_S", "0")
                    .output()
                    .unwrap();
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
                if waiting {
                    assert!(
                        wait.is_some_and(|value| value.contains("not run in time")),
                        "{name}: {facts}"
                    );
                } else {
                    assert_eq!(wait, None, "{name}: {facts}");
                }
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
