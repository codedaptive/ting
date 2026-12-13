#![cfg(target_os = "macos")]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

use crate::cleanup::{base_env, build_sandbox, run_sh_in, set_var};
use crate::test_dir::TestDir;

/// The fake's botlink: `list` names orphaned_by; a call of orphaned_by keeps its arguments.
const FAKE: &str = r##"#!/bin/sh
if [ "$1" = botlink ] && [ "$2" = list ]; then
  echo '{"tools":[{"name":"orphaned_by"}]}'
elif [ "$1" = botlink ] && [ "$2" = call ] && [ "$3" = orphaned_by ]; then
  printf '%s' "$4" >"$FAKE_DIR/orphaned-args.json"
  echo '{}'
else
  echo '{}'
fi
"##;

fn done_11_sh_sends_symbols_to_orphaned_by() {
    let root = TestDir::new("done-11-sh");
    let corpus = build_sandbox(&root.path, &[]);
    let fixture = root.path.join("crates/tessera-parity/tests/parity/done/xiu/fixture");
    fs::create_dir_all(fixture.parent().unwrap()).unwrap();
    assert!(Command::new("cp")
        .arg("-R")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/done/xiu/fixture"))
        .arg(&fixture)
        .status()
        .unwrap()
        .success());
    let bin = root.path.join("fake-tessera");
    fs::write(&bin, FAKE).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    let nm = root.path.join("jin-bin/nm");
    fs::write(&nm, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&nm, fs::Permissions::from_mode(0o755)).unwrap();
    let mut env = base_env(&root.path, &corpus);
    set_var(&mut env, "TMPDIR", root.path.to_str().unwrap());
    set_var(&mut env, "TESSERA_BIN", bin.to_str().unwrap());
    let out = run_sh_in(&root.path.join("crates/tessera-parity/tests/parity/bin/done-11.sh"), &[], &env, &root.path);
    let args = fs::read_to_string(root.path.join("orphaned-args.json"))
        .unwrap_or_else(|_| panic!("b3 was not called: {} {}", out.stdout, out.stderr));
    let args: serde_json::Value = serde_json::from_str(&args).unwrap();
    assert_eq!(args.get("symbols"), Some(&serde_json::json!(["src/other.rs::wrap"])), "b3: {args}");
    assert!(args.get("ids").is_none(), "b3: {args}");
}

case_table! {
    done_11_sh_sends_symbols_to_orphaned_by,
}
