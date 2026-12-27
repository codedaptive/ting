// codechi:test zit
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use crate::test_dir::TestDir;

const DATE: &str = "#!/bin/sh\necho $(( $(cat \"$FAKE_DIR/clock\") / 10 ))\n";
const SLEEP: &str = "#!/bin/sh\necho $(( $(cat \"$FAKE_DIR/clock\") + 2 )) >\"$FAKE_DIR/next\"\nmv \"$FAKE_DIR/next\" \"$FAKE_DIR/clock\"\n";
const SCRIPT: &str = r#"
. "$PARITY_DIR/bin/lib.sh" || exit 9
probe() { cat "$FAKE_DIR/clock" >>"$FAKE_DIR/probes"; return "$1"; }
wait_until 2 probe "$1"
"#;

#[test]
fn wait_until_gives_up_no_sooner_than_its_bound() {
    let rows = [
        ("late start", "10009", "1", 1),
        ("whole second", "10000", "1", 1),
        ("success", "10000", "0", 0),
    ];
    let mut failed = Vec::new();
    for (name, start, probe_exit, code) in rows {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("wait-until");
            dir.write("clock", &format!("{start}\n"));
            for (command, text) in [("date", DATE), ("sleep", SLEEP)] {
                let rel = format!("shim/{command}");
                dir.write(&rel, text);
                fs::set_permissions(dir.path.join(&rel), fs::Permissions::from_mode(0o755))
                    .unwrap();
            }
            let path = format!(
                "{}:{}",
                dir.path.join("shim").display(),
                std::env::var("PATH").unwrap_or_default()
            );
            let out = Command::new("sh")
                .args(["-c", SCRIPT, "sh", probe_exit])
                .env_clear()
                .env("PATH", path)
                .env(
                    "PARITY_DIR",
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"),
                )
                .env("PARITY_WORK", dir.path.join("work"))
                .env("FAKE_DIR", &dir.path)
                .output()
                .unwrap();
            assert_eq!(
                out.status.code(),
                Some(code),
                "{name}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            let probes = dir.read("probes");
            assert_eq!(probes.lines().next(), Some(start), "{name}");
            if code == 0 {
                assert_eq!(probes.lines().count(), 1, "{name}");
            } else {
                let end: i64 = dir.read("clock").trim().parse().unwrap();
                let start: i64 = start.parse().unwrap();
                assert!(end - start >= 20, "{name}: start={start} end={end}");
            }
        })
        .is_err()
        {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
