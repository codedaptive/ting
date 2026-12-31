// codechi:test zit
use crate::test_dir::TestDir;
use std::path::Path;
use std::process::Command;

const SCRIPT: &str = r#"
set -e
. "$PARITY_DIR/bin/lib.sh"
. "$PARITY_DIR/scenarios/lineage/depth.sh"
out="$ROOT/out"; clone="$ROOT/clone"; run_dir="$ROOT/run"
mkdir -p "$out" "$clone" "$run_dir/levels" "$PARITY_STATE"
broke() { echo "$*" >&2; exit 1; }
ninth_after
"#;

#[test]
fn ninth_after_copies_rotated_builder_log_rows() {
    let rows = [
        (
            "rotated",
            Some("2026-12-24T10:00:00.000Z job start sync /r/levels/9\n"),
            Some("2026-12-24T10:00:01.000Z job end sync /r/levels/9 ok\n"),
            "2026-12-24T10:00:00.000Z job start sync /r/levels/9\n2026-12-24T10:00:01.000Z job end sync /r/levels/9 ok\n",
        ),
        ("no log", None, None, ""),
    ];
    let mut failed = Vec::new();
    for (name, rotated, current, expected) in rows {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("lineage-depth");
            if let Some(text) = rotated {
                dir.write("state/builder.log.1", text);
            }
            if let Some(text) = current {
                dir.write("state/builder.log", text);
            }
            let out = Command::new("sh")
                .args(["-c", SCRIPT])
                .env_clear()
                .env("PATH", std::env::var("PATH").unwrap_or_default())
                .env("ROOT", &dir.path)
                .env("PARITY_STATE", dir.path.join("state"))
                .env("PARITY_WORK", dir.path.join("work"))
                .env(
                    "PARITY_DIR",
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"),
                )
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(0), "{name}: {}", String::from_utf8_lossy(&out.stderr));
            assert_eq!(dir.read("out/ninth/builder.log"), expected, "{name}");
        })
        .is_err()
        {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
