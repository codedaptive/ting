#![cfg(target_os = "macos")]

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::cleanup::{base_env, build_sandbox, run_sh_in, set_var, ShortRoot};
use crate::test_dir::TestDir;

fn done_9_sh_refuses_only_overlong_state_socket_paths() {
    let root = TestDir::new("9");
    let short_root = ShortRoot::new(&root.path, 74);
    let work_root = short_root.as_ref().map_or(&root.path, |root| &root.0);
    let corpus = build_sandbox(&root.path, &[]);
    fs::copy("/usr/bin/true", root.path.join("tessera-true")).unwrap();
    let shim = root.path.join("jin-bin/git");
    fs::write(&shim, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
    let mut env = base_env(&root.path, &corpus);
    set_var(&mut env, "TMPDIR", root.path.to_str().unwrap());
    set_var(&mut env, "TESSERA_BIN", root.path.join("tessera-true").to_str().unwrap());
    let script = root.path.join("crates/tessera-parity/tests/parity/bin/done-9.sh");
    // done-9.sh:57 accepts 76 bytes; :71 runs judged-tree.sh, which refuses at :36 because
    // /usr/bin/true names no commit and the cleared environment has no TESSERA_BUILD_COMMIT.
    let mut failed = Vec::new();
    for (name, bytes, refused) in [("boundary", 76, false), ("over limit", 77, true)] {
        if std::panic::catch_unwind(|| {
            let dir = work_root.join("a".repeat(bytes - work_root.as_os_str().len() - 1));
            assert_eq!(dir.as_os_str().len(), bytes, "{name}");
            let out = run_sh_in(&script, &["--work", dir.to_str().unwrap()], &env, &root.path);
            if refused {
                assert_eq!(out.code, 2, "{name}: {} {}", out.stdout, out.stderr);
                assert!(out.stderr.contains("100-byte limit"), "{name}: {}", out.stderr);
                assert!(!dir.exists(), "{name}: work directory was created");
            } else {
                assert_eq!(out.code, 2, "{name}: {} {}", out.stdout, out.stderr);
                assert!(out.stderr.contains("judged-tree: no judged commit"), "{name}: {}", out.stderr);
                assert!(!out.stderr.contains("100-byte limit"), "{name}: {}", out.stderr);
            }
        }).is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

case_table! {
    done_9_sh_refuses_only_overlong_state_socket_paths,
}
