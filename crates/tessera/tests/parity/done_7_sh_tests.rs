// codechi:test zit
#![cfg(target_os = "macos")]

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::cleanup::{base_env, build_sandbox, run_sh_in, set_var, ShortRoot};
use crate::test_dir::TestDir;

#[test]
fn done_7_sh_refuses_only_overlong_state_socket_paths() {
    let root = TestDir::new("7");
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
    let script = root.path.join("crates/tessera/tests/parity/bin/done-7.sh");
    let mut failed = Vec::new();
    for (name, bytes, refused) in [("boundary", 82, false), ("over limit", 83, true)] {
        if std::panic::catch_unwind(|| {
            let dir = work_root.join("a".repeat(bytes - work_root.as_os_str().len() - 1));
            assert_eq!(dir.as_os_str().len(), bytes, "{name}");
            let out = run_sh_in(&script, &["--drive-only", "--work", dir.to_str().unwrap()], &env, &root.path);
            if refused {
                assert_eq!(out.code, 2, "{name}: {} {}", out.stdout, out.stderr);
                assert!(out.stderr.contains("100-byte limit"), "{name}: {}", out.stderr);
                assert!(!dir.exists(), "{name}: work directory was created");
            } else {
                assert!(!out.stderr.contains("100-byte limit"), "{name}: {}", out.stderr);
            }
        }).is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn done_7_routing_collects_hashes_and_held_builder_evidence() {
    let mut failed = Vec::new();
    for case in ["hashes", "empty", "matched", "unmatched", "worker", "builder", "status"] {
        if std::panic::catch_unwind(|| {
            let root = TestDir::new("routing");
            if case == "hashes" {
                fs::create_dir_all(root.path.join(".ccting/sub")).unwrap();
                for name in ["a.db", "sub/b.db"] {
                    fs::write(root.path.join(".ccting").join(name), "alpha").unwrap();
                }
                for name in ["a.db-wal", "a.db-shm"] {
                    fs::write(root.path.join(".ccting").join(name), "ignored").unwrap();
                }
            }
            if case == "worker" || case == "builder" {
                fs::create_dir_all(root.path.join(".ccting")).unwrap();
                fs::write(root.path.join(".ccting/a.db"), "alpha").unwrap();
            }
            fs::write(root.path.join("input"), "worker input\n").unwrap();
            fs::write(root.path.join("stub.sh"), r#"
                if [ "$CASE" = worker ]; then
                    cat
                    printf beta > "$STATE/.ccting/a.db"
                    exit 5
                fi
                if [ "$CASE" = status ]; then
                    echo ok
                    exit 0
                fi
                if [ "$CASE" = matched ] || [ "$CASE" = builder ]; then
                    printf '{"pid":%s,"serverPid":1}\n' "$$" > "$STATE/builder.pid"
                    printf '{"op":"ready","pid":%s}\n' "$$"
                    echo diagnostic >&2
                    while IFS= read -r line; do :; done
                    rm "$STATE/builder.pid"
                    echo 'stdin closed'
                    exit 0
                fi
                printf '{"op":"ready","pid":%s}\n' "$$"
                printf '{"pid":%s,"serverPid":1}\n' "$(( $$ + 1 ))" > "$STATE/builder.pid"
                echo diagnostic >&2
                exit 3
            "#).unwrap();
            let out = std::process::Command::new("sh")
                .arg("-c")
                .arg(r#"
                    . "$PARITY_DIR/bin/lib.sh"
                    . "$PARITY_DIR/bin/done_7_routing.sh"
                    case "$CASE" in
                        hashes|empty) index_hashes "$PWD" hashes ;;
                        worker|builder|status) run_row "$STATE" fifo result input "$STATE" "$CASE" sh stub.sh ;;
                        *) held_run "$STATE" fifo result sh stub.sh ;;
                    esac
                "#)
                .env("PARITY_DIR", std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity"))
                .env("TMPDIR", &root.path)
                .env("STATE", &root.path)
                .env("CASE", case)
                .current_dir(&root.path)
                .output().unwrap();
            if !["worker", "builder", "status"].contains(&case) {
                assert!(out.status.success(), "{case}: {}", String::from_utf8_lossy(&out.stderr));
            }
            if ["worker", "builder", "status"].contains(&case) {
                let file = |suffix: &str| root.path.join(format!("result.{suffix}"));
                assert_eq!(fs::read_to_string(file("code")).unwrap(), if case == "worker" { "5\n" } else { "0\n" }, "{case}");
                let stdout = fs::read_to_string(file("out")).unwrap();
                if case == "status" {
                    assert_eq!(stdout, "ok\n", "{case}");
                    assert!(!file("before").exists() && !file("after").exists(), "{case}");
                } else {
                    let alpha = "8ed3f6ad685b959ead7022518e1af76cd816f8e8ec7ccdda1ed4018e8f2223f8";
                    let beta = "f44e64e75f3948e9f73f8dfa94721c4ce8cbb4f265c4790c702b2d41cfbf2753";
                    let line = |digest: &str| format!("{digest}  {}/.ccting/a.db\n", root.path.display());
                    assert_eq!(fs::read_to_string(file("before")).unwrap(), line(alpha), "{case}");
                    assert_eq!(fs::read_to_string(file("after")).unwrap(), line(if case == "worker" { beta } else { alpha }), "{case}");
                    if case == "worker" {
                        assert_eq!(stdout, "worker input\n", "{case}");
                        assert!(!file("lock").exists(), "{case}");
                    } else {
                        let (ready, rest) = stdout.split_once('\n').unwrap();
                        let pid = ready.strip_prefix("{\"op\":\"ready\",\"pid\":").unwrap().strip_suffix('}').unwrap();
                        assert!(pid.parse::<u32>().unwrap() > 0, "{case}");
                        assert_eq!(rest, "stdin closed\n", "{case}");
                        assert_eq!(fs::read_to_string(file("lock")).unwrap(), format!("{{\"pid\":{pid},\"serverPid\":1}}\n"), "{case}");
                    }
                }
            } else if case == "hashes" || case == "empty" {
                let digest = "8ed3f6ad685b959ead7022518e1af76cd816f8e8ec7ccdda1ed4018e8f2223f8";
                let expected = if case == "hashes" {
                    format!("{digest}  {}/.ccting/a.db\n{digest}  {}/.ccting/sub/b.db\n", root.path.display(), root.path.display())
                } else { String::new() };
                assert_eq!(fs::read_to_string(root.path.join("hashes")).unwrap(), expected, "{case}");
            } else {
                assert_eq!(fs::read_to_string(root.path.join("result.code")).unwrap(), if case == "matched" { "0\n" } else { "3\n" }, "{case}");
                assert_eq!(fs::read_to_string(root.path.join("result.err")).unwrap(), "diagnostic\n", "{case}");
                assert!(!root.path.join("fifo").exists(), "{case}: fifo remains");
                if case == "matched" {
                    let stdout = fs::read_to_string(root.path.join("result.out")).unwrap();
                    let (ready, rest) = stdout.split_once('\n').unwrap();
                    let pid = ready.strip_prefix("{\"op\":\"ready\",\"pid\":").unwrap().strip_suffix('}').unwrap();
                    assert!(pid.parse::<u32>().unwrap() > 0, "{case}");
                    assert_eq!(rest, "stdin closed\n", "{case}");
                    assert_eq!(fs::read_to_string(root.path.join("result.lock")).unwrap(), format!("{{\"pid\":{pid},\"serverPid\":1}}\n"), "{case}");
                } else {
                    assert!(!root.path.join("result.lock").exists(), "{case}: unexpected lock");
                }
            }
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
