// codechi:test zit
use crate::test_dir::TestDir;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

const SCRIPT: &str = r#"
. "$PARITY_DIR/bin/lib.sh" || exit 9
for source in "$PARITY_DIR"/scenarios/lineage/*.sh; do
  [ "${source##*/}" = run-shape.sh ] || . "$source"
done
REAL_STAT=$(command -v stat); export REAL_STAT
PATH="$ROOT/bin:$PATH"; export PATH
run_dir="$ROOT"; facts="$ROOT/facts"
case $(uname) in Darwin) stat_flag=-f; stat_fmt=%z ;; *) stat_flag=-c; stat_fmt=%s ;; esac
broke() { echo "broke: $*" >&2; exit 1; }
size t "$ROOT/tree"
"#;

#[test]
fn size_skips_vanished_files_and_reports_other_failures() {
    let rows = [
        ("vanished file skipped", "vanish", true, Some("kb_t\t3\n")),
        ("unreadable directory breaks", "unreadable", false, None),
        ("existing file stat failure breaks", "stat-failure", false, None),
        ("all present", "present", true, Some("kb_t\t3\n")),
    ];
    let failed = std::thread::scope(|scope| {
        let handles = rows.map(|(name, mode, success, expected)| {
            let handle = scope.spawn(move || {
                let dir = TestDir::new("lineage-size");
                fs::create_dir_all(dir.path.join("home")).unwrap();
                fs::create_dir_all(dir.path.join("tree")).unwrap();
                fs::write(dir.path.join("tree/a.txt"), vec![b'a'; 1500]).unwrap();
                fs::write(dir.path.join("tree/b.txt"), vec![b'b'; 700]).unwrap();
                if mode == "vanish" {
                    fs::write(dir.path.join("tree/gone.txt"), b"gone").unwrap();
                }
                if mode == "unreadable" {
                    fs::create_dir(dir.path.join("tree/locked")).unwrap();
                    fs::write(dir.path.join("tree/locked/file"), b"hidden").unwrap();
                    fs::set_permissions(dir.path.join("tree/locked"), fs::Permissions::from_mode(0o000)).unwrap();
                }
                if mode == "vanish" || mode == "stat-failure" {
                    dir.write("bin/stat", r#"#!/bin/sh
for arg do
  case "$MODE:$arg" in
    vanish:*/gone.txt) rm -f "$arg" ;;
    stat-failure:*/a.txt) exit 1 ;;
  esac
done
exec "$REAL_STAT" "$@"
"#);
                    fs::set_permissions(dir.path.join("bin/stat"), fs::Permissions::from_mode(0o755)).unwrap();
                }
                let output = Command::new("sh")
                    .args(["-c", SCRIPT])
                    .env_clear()
                    .env("PATH", std::env::var("PATH").unwrap_or_default())
                    .env("HOME", &dir.path)
                    .env("ROOT", &dir.path)
                    .env("MODE", mode)
                    .env("PARITY_DIR", Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"))
                    .output();
                if mode == "unreadable" {
                    fs::set_permissions(dir.path.join("tree/locked"), fs::Permissions::from_mode(0o755)).unwrap();
                }
                let output = output.unwrap();
                assert_eq!(output.status.success(), success, "{name}: {}", String::from_utf8_lossy(&output.stderr));
                if let Some(expected) = expected {
                    assert_eq!(dir.read("facts"), expected, "{name}");
                } else {
                    assert!(String::from_utf8_lossy(&output.stderr).contains("broke: size t"), "{name}: {}", String::from_utf8_lossy(&output.stderr));
                }
            });
            (name, handle)
        });
        handles.into_iter().filter_map(|(name, handle)| handle.join().is_err().then_some(name)).collect::<Vec<_>>()
    });
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
