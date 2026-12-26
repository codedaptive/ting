// codechi:test zit
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use crate::test_dir::TestDir;

const DATE: &str = "#!/bin/sh\ncat \"$FAKE_DIR/clock\"\n";
const SLEEP: &str = "#!/bin/sh\necho $(( $(cat \"$FAKE_DIR/clock\") + 1 )) >\"$FAKE_DIR/next\"\nmv \"$FAKE_DIR/next\" \"$FAKE_DIR/clock\"\n";
const SCRIPT: &str = r#"
. "$PARITY_DIR/bin/lib.sh" || exit 9
probe() { cat "$FAKE_DIR/clock" >>"$FAKE_DIR/probes"; return "$1"; }
wait_until 2 probe "$1"
"#;

#[test]
fn wait_until_never_probes_once_its_deadline_has_passed() {
    let rows = [("never succeeds", "1", 1, "1000\n1001\n"), ("succeeds at once", "0", 0, "1000\n")];
    for (name, probe_exit, code, probes) in rows {
        let dir = TestDir::new("wait-until");
        dir.write("clock", "1000\n");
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
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{name}: {}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(dir.read("probes"), probes, "{name}");
    }
}
