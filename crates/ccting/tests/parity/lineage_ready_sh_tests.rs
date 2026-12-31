// codechi:test zit
use crate::test_dir::TestDir;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

const SCRIPT: &str = r#"
. "$PARITY_DIR/bin/lib.sh" || exit 9
for source in "$PARITY_DIR"/scenarios/lineage/*.sh; do
  [ "${source##*/}" = run-shape.sh ] || . "$source"
done
out="$ROOT/out"; facts="$ROOT/facts"; deep="$ROOT/link"; PARITY_STATE="$ROOT/state"
first_ready=; status_seen=
broke() { echo "broke: $*" >&2; exit 1; }
ready_record 3
"#;

#[test]
fn ready_record_selects_builder_start_lines_for_both_paths() {
    let rows = [
        (
            "real",
            "",
            "t1 job start open REAL\nt2 job start sync REAL\n",
            "t1 job start open REAL\nt2 job start sync REAL\n",
            "t1 job start open REAL",
        ),
        (
            "link",
            "",
            "t1 job start open LINK\n",
            "t1 job start open LINK\n",
            "t1 job start open LINK",
        ),
        ("other", "", "t1 job start open /elsewhere\n", "", ""),
        ("end", "", "t1 job end open REAL\n", "", ""),
        (
            "rotated",
            "t1 job start open REAL\n",
            "t2 job start sync REAL\n",
            "t1 job start open REAL\nt2 job start sync REAL\n",
            "t1 job start open REAL",
        ),
    ];
    let mut failed = Vec::new();
    for (name, old, log, expected, first) in rows {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("ready-record");
            fs::create_dir_all(dir.path.join("real")).unwrap();
            symlink(dir.path.join("real"), dir.path.join("link")).unwrap();
            fs::create_dir_all(dir.path.join("out/depth")).unwrap();
            fs::create_dir_all(dir.path.join("out/first-call")).unwrap();
            fs::create_dir_all(dir.path.join("state")).unwrap();
            dir.write("out/depth/ready-level-3.txt", "ready\n");
            let expand = |text: &str| {
                text.replace(
                    "REAL",
                    fs::canonicalize(dir.path.join("real"))
                        .unwrap()
                        .to_str()
                        .unwrap(),
                )
                .replace("LINK", dir.path.join("link").to_str().unwrap())
            };
            dir.write("state/builder.log", &expand(log));
            if !old.is_empty() {
                dir.write("state/builder.log.1", &expand(old));
            }
            let out = Command::new("sh")
                .args(["-c", SCRIPT])
                .env_clear()
                .env("PATH", std::env::var("PATH").unwrap_or_default())
                .env("ROOT", &dir.path)
                .env(
                    "PARITY_DIR",
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"),
                )
                .env("PARITY_WORK", dir.path.join("work"))
                .output()
                .unwrap();
            assert_eq!(
                out.status.code(),
                Some(0),
                "{name}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(
                dir.read("out/first-call/level-3-builder.txt"),
                expand(expected),
                "{name}"
            );
            let facts = dir.read("facts");
            assert_eq!(
                facts
                    .lines()
                    .find_map(|line| line.strip_prefix("builder_line_3\t")),
                Some(expand(first).as_str()),
                "{name}: {facts}"
            );
        })
        .is_err()
        {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
