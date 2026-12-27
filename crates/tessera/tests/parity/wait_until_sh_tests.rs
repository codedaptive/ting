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
fn wait_until_never_probes_once_its_deadline_has_passed() {
    let rows = [
        ("late start", "10009", "1", 1, "10009\n10011\n10013\n10015\n10017\n10019\n10021\n10023\n10025\n10027\n10029\n"),
        ("whole second", "10000", "1", 1, "10000\n10002\n10004\n10006\n10008\n10010\n10012\n10014\n10016\n10018\n10020\n10022\n10024\n10026\n10028\n"),
        ("success", "10000", "0", 0, "10000\n"),
    ];
    let mut failed = Vec::new();
    for (name, start, probe_exit, code, probes) in rows {
        if std::panic::catch_unwind(|| {
            let dir = TestDir::new("wait-until");
            dir.write("clock", &format!("{start}\n"));
            for (command, text) in [("date", DATE), ("sleep", SLEEP)] {
                let rel = format!("shim/{command}");
                dir.write(&rel, text);
                fs::set_permissions(dir.path.join(&rel), fs::Permissions::from_mode(0o755)).unwrap();
            }
            let path = format!("{}:{}", dir.path.join("shim").display(), std::env::var("PATH").unwrap_or_default());
            let out = Command::new("sh")
                .args(["-c", SCRIPT, "sh", probe_exit])
                .env_clear()
                .env("PATH", path)
                .env("PARITY_DIR", Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"))
                .env("PARITY_WORK", dir.path.join("work"))
                .env("FAKE_DIR", &dir.path)
                .output().unwrap();
            assert_eq!(out.status.code(), Some(code), "{name}: {}", String::from_utf8_lossy(&out.stderr));
            assert_eq!(dir.read("probes"), probes, "{name}");
        }).is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
