// codechi:test zit
#![cfg(target_os = "macos")]

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::cleanup::{base_env, build_sandbox, run_sh_in, set_var, ShortRoot};
use crate::test_dir::TestDir;

#[test]
fn done_6_sh_refuses_overlong_state_socket_paths() {
    let root = TestDir::new("6");
    let short_root = ShortRoot::new(&root.path, 80);
    let work_root = short_root.as_ref().map_or(&root.path, |root| &root.0);
    let corpus = build_sandbox(&root.path, &[]);
    fs::copy("/usr/bin/true", root.path.join("tessera-true")).unwrap();
    let shim = root.path.join("tool-bin/git");
    fs::write(&shim, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
    let mut env = base_env(&root.path, &corpus);
    set_var(&mut env, "TMPDIR", root.path.to_str().unwrap());
    set_var(&mut env, "TESSERA_BIN", root.path.join("tessera-true").to_str().unwrap());
    let script = root.path.join("crates/tessera/tests/parity/bin/done-6.sh");
    let mut failed = Vec::new();
    for (name, bytes, refused) in [("accepted", 82, false), ("over limit", 83, true)] {
        if std::panic::catch_unwind(|| {
            let dir = work_root.join("a".repeat(bytes - work_root.as_os_str().len() - 1));
            assert_eq!(dir.as_os_str().len(), bytes, "{name}");
            let out = run_sh_in(&script, &["--drive-only", "--work", dir.to_str().unwrap()], &env, &root.path);
            if refused {
                assert_eq!(out.code, 2, "{name}: {} {}", out.stdout, out.stderr);
                assert!(out.stderr.contains("100-byte limit"), "{name}: {}", out.stderr);
                assert!(!dir.exists(), "{name}: work directory was created");
            } else {
                assert_eq!(out.code, 1, "{name}: {} {}", out.stdout, out.stderr);
                assert!(out.stderr.contains("cannot commit the base"), "{name}: {}", out.stderr);
                assert!(!out.stderr.contains("100-byte limit"), "{name}: {}", out.stderr);
            }
        }).is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn done_6_sh_drive_builds_lineage_from_version_control() {
    let root = TestDir::new("6-vcs");
    let short_root = ShortRoot::new(&root.path, 79);
    let work_root = short_root.as_ref().map_or(&root.path, |root| &root.0);
    let dir = work_root.join("d6");
    let corpus = build_sandbox(&root.path, &[]);
    fs::copy(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool/tessera.sh"),
        root.path.join("crates/tessera/tests/parity/tool/tessera.sh"),
    ).unwrap();
    let nm = root.path.join("tool-bin/nm");
    fs::write(&nm, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&nm, fs::Permissions::from_mode(0o755)).unwrap();
    let bin = root.path.join("fake-tessera");
    fs::write(&bin, r##"#!/bin/sh
printf '%s\n' "$*" >>"$FAKE_DIR/calls"
case "$1" in
  botlink)
    printf 'parent=%s\n' "$(git config --get branch.work.ccvcslibParent)" >>"$FAKE_DIR/parents"
    mkdir -p .ccting && : > .ccting/ccting.db
    echo '{}'
    ;;
  status)
    count=0
    [ ! -f "$FAKE_DIR/status-count" ] || count=$(cat "$FAKE_DIR/status-count")
    count=$((count + 1))
    echo "$count" >"$FAKE_DIR/status-count"
    case "$count" in
      1) echo '{"layerBuild":{"state":"built"},"indexState":[{"folder":"/w","revision":"a","writes":1,"generation":1}]}' ;;
      2) echo '{"layerBuild":{"state":"running"},"indexState":[{"folder":"/w","revision":"a","writes":1,"generation":1},{"folder":"main","revision":"b","writes":1,"graph":"g1"}]}' ;;
      *) echo '{"layerBuild":{"state":"built"},"indexState":[{"folder":"/w","revision":"a","writes":1,"generation":1},{"folder":"main","revision":"b","writes":1,"graph":"g1"}]}' ;;
    esac
    ;;
  *)
    if [ "$#" -eq 3 ] && [ "$1" = query ] && [ "$2" = added ] && [ "$3" = -j ]; then
      pwd >>"$FAKE_DIR/added-cwd"
    fi
    echo '{}'
    ;;
esac
"##).unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    let mut env = base_env(&root.path, &corpus);
    set_var(&mut env, "TMPDIR", root.path.to_str().unwrap());
    set_var(&mut env, "TESSERA_BIN", bin.to_str().unwrap());
    let out = run_sh_in(
        &root.path.join("crates/tessera/tests/parity/bin/done-6.sh"),
        &["--drive-only", "--work", dir.to_str().unwrap()],
        &env,
        &root.path,
    );
    let diag = format!("stdout: {}\nstderr: {}", out.stdout, out.stderr);
    assert_eq!(out.code, 0, "{diag}");
    let read = |path| fs::read_to_string(path).unwrap_or_else(|error| panic!("{error}: {diag}"));
    assert!(!read(root.path.join("calls")).lines().any(|line| line.starts_with("project")), "{diag}");
    assert_eq!(read(root.path.join("parents")).lines().next(), Some("parent=main"), "{diag}");
    assert_eq!(read(root.path.join("status-count")).trim(), "3", "{diag}");
    assert!(!dir.join("evidence/layer-wait.txt").exists(), "{diag}");
    let status: serde_json::Value = serde_json::from_str(&read(dir.join("evidence/status.json")))
        .unwrap_or_else(|error| panic!("{error}: {diag}"));
    assert_eq!(status["indexState"].as_array().map(Vec::len), Some(2), "{diag}");
    assert_eq!(status["layerBuild"]["state"].as_str(), Some("built"), "{diag}");
    let added_cwd = read(root.path.join("added-cwd"));
    let lines: Vec<_> = added_cwd.lines().collect();
    assert_eq!(lines.len(), 3, "{diag}");
    for (line, suffix) in lines.iter().zip(["/repos/wt", "/repos/base", "/repos/fresh"]) {
        assert!(line.ends_with(suffix), "{line} does not end with {suffix}: {diag}");
    }
    assert!(dir.join("evidence/base-added.txt").exists(), "{diag}");
    let head = read(dir.join("evidence/worktree-head.txt"));
    let head = head.trim();
    assert_eq!(head.len(), 40, "{diag}");
    assert!(head.bytes().all(|byte| byte.is_ascii_hexdigit()), "{diag}");
}
