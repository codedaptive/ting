// codechi:test zit
//! The usage errors of the scripts whose harness.conf variable has no default.
use std::fs;

use crate::cleanup::{base_env, build_sandbox, copy_dir, copy_lineage, run_sh, run_sh_in, set_var};
use crate::test_dir::TestDir;

const RUN_SHAPE: &str = "scenarios/lineage/run-shape.sh";

#[test]
fn each_unset_variable_is_a_usage_error_naming_it() {
    let cases = [
        ("prepare-fork.sh", &[][..], "FORK_SOURCE"),
        ("prepare-corpus.sh", &[][..], "CORPUS_SOURCE"),
        ("prepare-corpus.sh", &["ting"][..], "TING_CORPUS_SOURCE"),
        ("lang-fetch.sh", &[][..], "LANG_TEST_DIR"),
        ("lang-harness.sh", &["fork"][..], "LANG_TEST_DIR"),
    ];
    for (script, args, var) in cases {
        let root = TestDir::new("harness-conf-usage");
        let commit = build_sandbox(&root.path, &[]);
        let work = root.path.join("empty-work");
        fs::create_dir_all(&work).unwrap();
        let mut env = base_env(&root.path, &commit);
        set_var(&mut env, "PARITY_WORK", &work.display().to_string());
        env.retain(|(k, _)| k != var);
        let out = run_sh(&root.path.join("crates/tessera/tests/parity/bin").join(script), args, &env);
        assert_eq!(out.code, 2, "{script}: {}{}", out.stdout, out.stderr);
        assert!(out.stderr.contains(var), "{script}: stderr does not name {var}: {}", out.stderr);
    }
}

#[test]
fn each_empty_large_setting_is_a_usage_error_naming_it() {
    let cases = [
        ("bin/prepare-corpus.sh", &["large"][..], &[("LARGE_CORPUS_COMMIT", "")][..], &[][..], "LARGE_CORPUS_COMMIT"),
        ("bin/prepare-corpus.sh", &["large"][..], &[][..], &["LARGE_CORPUS_SOURCE"][..], "LARGE_CORPUS_SOURCE"),
        (RUN_SHAPE, &["large", "plain-4"][..], &[("LARGE_NARROW", "")][..], &[][..], "LARGE_NARROW"),
        (RUN_SHAPE, &["large", "plain-4"][..], &[("LARGE_WIDE", "")][..], &[][..], "LARGE_WIDE"),
        (RUN_SHAPE, &["large", "plain-4"][..], &[][..], &["LARGE_NARROW"][..], "LARGE_NARROW"),
        (RUN_SHAPE, &["large", "plain-4"][..], &[][..], &["LARGE_WIDE"][..], "LARGE_WIDE"),
    ];
    let mut failed = Vec::new();
    for (script, args, set, removed, var) in cases {
        let root = TestDir::new("harness-conf-large");
        let commit = build_sandbox(&root.path, &[]);
        let parity = root.path.join("crates/tessera/tests/parity");
        copy_lineage(&root.path);
        let work = root.path.join("empty-work");
        fs::create_dir_all(&work).unwrap();
        let mut env = base_env(&root.path, &commit);
        set_var(&mut env, "PARITY_WORK", &work.display().to_string());
        for (key, value) in set {
            set_var(&mut env, key, value);
        }
        env.retain(|(k, _)| !removed.contains(&k.as_str()));
        let answers = root.path.join("answers");
        let dirs = [root.path.join("run").display().to_string(), answers.display().to_string()];
        let mut argv = args.to_vec();
        if script == RUN_SHAPE {
            argv.extend(dirs.iter().map(String::as_str));
        }
        let out = run_sh(&parity.join(script), &argv, &env);
        let mut wrong = Vec::new();
        if out.code != 2 {
            wrong.push(format!("exit {}, want 2", out.code));
        }
        if !out.stderr.contains(var) {
            wrong.push(format!("stderr does not name {var}"));
        }
        if script == RUN_SHAPE && answers.exists() {
            wrong.push("answers folder created".to_string());
        }
        if !wrong.is_empty() {
            failed.push(format!("{script} {var}: {}; stdout: {} stderr: {}", wrong.join(", "), out.stdout, out.stderr));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn a_ccting_above_the_run_is_refused_before_anything_is_made() {
    let rows = ["foreign above the run folder", "none", "foreign above the given clone"];
    let mut failed = Vec::new();
    for name in rows {
        if std::panic::catch_unwind(|| {
            let root = TestDir::new("harness-foreign-ccting");
            let commit = build_sandbox(&root.path, &[]);
            copy_lineage(&root.path);
            copy_dir(
                &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool"),
                &root.path.join("crates/tessera/tests/parity/tool"),
            );
            let mut env = base_env(&root.path, &commit);
            env.retain(|(key, _)| key != "TESSERA_BIN");
            let test_root = fs::canonicalize(&root.path).unwrap();
            let answers = test_root.join("answers");
            let run = test_root.join("outer/run");
            fs::create_dir_all(&run).unwrap();
            let foreign = if name == "foreign above the given clone" {
                let clone = test_root.join("g/clone");
                fs::create_dir_all(&clone).unwrap();
                set_var(&mut env, "PARITY_GIVEN_CLONE", &clone.display().to_string());
                set_var(&mut env, "PARITY_GIVEN_LEVELS", &format!("{0} {0} {0} {0}", clone.display()));
                test_root.join("g/.ccting")
            } else {
                test_root.join("outer/.ccting")
            };
            if name != "none" {
                fs::create_dir_all(&foreign).unwrap();
            }
            let shape = if name == "foreign above the given clone" { "given-4" } else { "plain-4" };
            let run_arg = run.display().to_string();
            let answers_arg = answers.display().to_string();
            let out = run_sh(
                &root.path.join("crates/tessera/tests/parity").join(RUN_SHAPE),
                &["ting", shape, &run_arg, &answers_arg],
                &env,
            );
            if name == "none" {
                assert_eq!(out.code, 1, "{name}: {}", out.stderr);
                let facts = fs::read_to_string(answers.join("ting-plain-4/facts.tsv")).unwrap();
                assert!(facts.lines().any(|line| line == "broke\trun: setup or cleanup exit 3"), "{name}: {facts}");
            } else {
                assert_eq!(out.code, 2, "{name}: {}", out.stderr);
                assert!(out.stderr.contains(&foreign.display().to_string()), "{name}: {}", out.stderr);
                assert!(!answers.exists(), "{name}");
                assert!(foreign.is_dir(), "{name}");
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn ccting_ancestor_checks_normalise_run_and_given_folders() {
    let rows = [
        ("own run dot", "outer/run", ".", "outer/run/.ccting", None, false, false),
        ("run parent traversal", "outer/work", "../run", "outer/work/.ccting", None, false, false),
        ("foreign above run dot", "outer/run", ".", "outer/.ccting", None, false, true),
        ("given clone parent traversal", "g/work", "absolute", "g/work/.ccting", Some("../clone"), false, false),
        ("foreign above given level", "outer/run", "absolute", "h/.ccting", Some("absolute"), true, true),
    ];
    let mut failed = Vec::new();
    for (name, cwd, run_arg, foreign, given_clone, given_levels, refused) in rows {
        if std::panic::catch_unwind(|| {
            let root = TestDir::new("harness-normalised-ccting");
            let commit = build_sandbox(&root.path, &[]);
            copy_lineage(&root.path);
            copy_dir(
                &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool"),
                &root.path.join("crates/tessera/tests/parity/tool"),
            );
            let test_root = fs::canonicalize(&root.path).unwrap();
            let run = test_root.join("outer/run");
            let cwd = test_root.join(cwd);
            let clone = test_root.join("g/clone");
            let level = test_root.join("h/level");
            let foreign = test_root.join(foreign);
            for folder in [&run, &cwd, &clone, &level, &foreign] {
                fs::create_dir_all(folder).unwrap();
            }
            let mut env = base_env(&root.path, &commit);
            env.retain(|(key, _)| key != "TESSERA_BIN");
            if let Some(value) = given_clone {
                let value = if value == "absolute" { clone.display().to_string() } else { value.to_string() };
                set_var(&mut env, "PARITY_GIVEN_CLONE", &value);
            }
            if given_levels {
                set_var(&mut env, "PARITY_GIVEN_LEVELS", &format!("{0} {1} {0} {0}", clone.display(), level.display()));
            }
            let answers = test_root.join("answers");
            let run_arg = if run_arg == "absolute" { run.display().to_string() } else { run_arg.to_string() };
            let shape = if given_levels { "given-4" } else { "plain-4" };
            let out = run_sh_in(
                &test_root.join("crates/tessera/tests/parity").join(RUN_SHAPE),
                &["ting", shape, &run_arg, &answers.display().to_string()],
                &env,
                &cwd,
            );
            if refused {
                assert_eq!(out.code, 2, "{name}: {}", out.stderr);
                assert!(out.stderr.contains(&foreign.display().to_string()), "{name}: {}", out.stderr);
                assert!(!answers.exists(), "{name}");
                assert!(foreign.is_dir(), "{name}");
            } else {
                assert_eq!(out.code, 1, "{name}: {}", out.stderr);
                assert!(!out.stderr.contains(".ccting folder sits above"), "{name}: {}", out.stderr);
                let facts = fs::read_to_string(answers.join("ting-plain-4/facts.tsv")).unwrap();
                assert!(facts.lines().any(|line| line == "broke\trun: setup or cleanup exit 3"), "{name}: {facts}");
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(unix)]
#[test]
fn ccting_ancestor_checks_follow_symlinks_physically() {
    let rows = [
        ("symlinked cwd parent traversal", "real/work", "link/work", "link/work", "../run", false),
        ("absolute run folder through a symlink", "real/sub", "alias", ".", "alias/run", true),
    ];
    let mut failed = Vec::new();
    for (name, target, link, cwd, run_arg, absolute) in rows {
        if std::panic::catch_unwind(|| {
            let root = TestDir::new("harness-symlink-ccting");
            let commit = build_sandbox(&root.path, &[]);
            copy_lineage(&root.path);
            copy_dir(
                &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool"),
                &root.path.join("crates/tessera/tests/parity/tool"),
            );
            let test_root = fs::canonicalize(&root.path).unwrap();
            let target = test_root.join(target);
            let link = test_root.join(link);
            let cwd = test_root.join(cwd);
            let foreign = test_root.join("real/.ccting");
            fs::create_dir_all(&target).unwrap();
            fs::create_dir_all(link.parent().unwrap()).unwrap();
            fs::create_dir_all(&foreign).unwrap();
            std::os::unix::fs::symlink(&target, &link).unwrap();
            let mut env = base_env(&root.path, &commit);
            env.retain(|(key, _)| key != "TESSERA_BIN");
            set_var(&mut env, "PWD", &cwd.display().to_string());
            let answers = test_root.join("answers");
            let run_arg = if absolute { test_root.join(run_arg).display().to_string() } else { run_arg.to_string() };
            let out = run_sh_in(
                &test_root.join("crates/tessera/tests/parity").join(RUN_SHAPE),
                &["ting", "plain-4", &run_arg, &answers.display().to_string()],
                &env,
                &cwd,
            );
            assert_eq!(out.code, 2, "{name}: {}", out.stderr);
            assert!(out.stderr.contains(&foreign.display().to_string()), "{name}: {}", out.stderr);
            assert!(!answers.exists(), "{name}");
            assert!(foreign.is_dir(), "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(unix)]
#[test]
fn a_run_shape_argument_that_cannot_resolve_is_a_usage_error_naming_it() {
    let mut failed = Vec::new();
    for name in ["empty answers argument", "file on the run path", "deleted current folder"] {
        if name == "deleted current folder" && unsafe { libc::geteuid() } == 0 {
            eprintln!("skipped deleted current folder as root");
            continue;
        }
        if std::panic::catch_unwind(|| {
            let root = TestDir::new("harness-unresolvable-argument");
            let commit = build_sandbox(&root.path, &[]);
            copy_lineage(&root.path);
            copy_dir(
                &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool"),
                &root.path.join("crates/tessera/tests/parity/tool"),
            );
            let test_root = fs::canonicalize(&root.path).unwrap();
            let run = test_root.join("outer/run");
            fs::create_dir_all(&run).unwrap();
            let answers = test_root.join("answers");
            let script = test_root.join("crates/tessera/tests/parity").join(RUN_SHAPE);
            let mut env = base_env(&root.path, &commit);
            env.retain(|(key, _)| key != "TESSERA_BIN");
            let run_arg = if name == "file on the run path" {
                let file = test_root.join("afile");
                fs::write(&file, "").unwrap();
                file.join("run").display().to_string()
            } else if name == "deleted current folder" {
                "run".to_string()
            } else {
                run.display().to_string()
            };
            let answers_arg = if name == "empty answers argument" { String::new() } else { answers.display().to_string() };
            let out = if name == "deleted current folder" {
                let doomed = test_root.join("doomed");
                fs::create_dir(&doomed).unwrap();
                let wrapper = test_root.join("gone-cwd.sh");
                fs::write(&wrapper, "cd \"$1\" && rmdir \"$1\" && shift && exec sh \"$@\"").unwrap();
                let out = run_sh_bounded(
                    &wrapper,
                    &[&doomed.display().to_string(), &script.display().to_string(), "ting", "plain-4", &run_arg, &answers_arg],
                    &env,
                    &test_root,
                );
                assert!(!doomed.exists(), "{name}");
                out
            } else {
                run_sh_bounded(&script, &["ting", "plain-4", &run_arg, &answers_arg], &env, &test_root)
            };
            let token = match name {
                "empty answers argument" => "answers argument",
                "deleted current folder" => "cannot resolve folder: run",
                _ => &run_arg,
            };
            assert_eq!(out.code, 2, "{name}: {}{}", out.stdout, out.stderr);
            assert!(out.stderr.contains(token), "{name}: {}", out.stderr);
            assert!(!answers.exists(), "{name}");
            if name == "empty answers argument" {
                assert!(!test_root.join("ting-plain-4").exists(), "{name}");
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(unix)]
struct LockedFolder(std::path::PathBuf);

#[cfg(unix)]
impl Drop for LockedFolder {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
    }
}

#[cfg(unix)]
struct BoundedChild(std::process::Child);

#[cfg(unix)]
impl Drop for BoundedChild {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

#[cfg(unix)]
fn run_sh_bounded(
    script: &std::path::Path,
    args: &[&str],
    env: &[(String, String)],
    cwd: &std::path::Path,
) -> crate::cleanup::ShRun {
    use std::io::Read;
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let mut child = BoundedChild(
        crate::cleanup::clean_command("sh", env)
            .arg(script)
            .args(args)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("sh runs"),
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    let status = loop {
        if let Some(status) = child.0.try_wait().expect("sh status is readable") {
            break status;
        }
        assert!(Instant::now() < deadline, "script ran past the 20 second bound (hung)");
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut stdout = String::new();
    let mut stderr = String::new();
    child.0.stdout.take().unwrap().read_to_string(&mut stdout).unwrap();
    child.0.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
    crate::cleanup::ShRun {
        code: status.code().unwrap_or(-1),
        stdout,
        stderr,
    }
}

#[cfg(unix)]
#[test]
fn an_unenterable_folder_on_a_path_is_a_usage_error_naming_it() {
    use std::os::unix::fs::PermissionsExt;

    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipped as root: folder permissions cannot deny access");
        return;
    }
    let mut failed = Vec::new();
    for (name, target) in [
        ("run folder", "run"),
        ("empty run folder", ""),
        ("given clone", "clone"),
        ("given level", "level"),
    ] {
        if std::panic::catch_unwind(|| {
            let root = TestDir::new("harness-unenterable-folder");
            let commit = build_sandbox(&root.path, &[]);
            copy_lineage(&root.path);
            copy_dir(
                &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/tool"),
                &root.path.join("crates/tessera/tests/parity/tool"),
            );
            let test_root = fs::canonicalize(&root.path).unwrap();
            let locked = test_root.join("locked");
            let _restore = LockedFolder(locked.clone());
            let inaccessible = locked.join(target);
            let run = test_root.join("outer/run");
            let ok = test_root.join("g/clone");
            for folder in [&inaccessible, &run, &ok] {
                fs::create_dir_all(folder).unwrap();
            }
            let mut env = base_env(&root.path, &commit);
            env.retain(|(key, _)| key != "TESSERA_BIN");
            let path = if target.is_empty() { String::new() } else { inaccessible.display().to_string() };
            if name == "given clone" {
                set_var(&mut env, "PARITY_GIVEN_CLONE", &path);
            } else if name == "given level" {
                set_var(
                    &mut env,
                    "PARITY_GIVEN_LEVELS",
                    &format!("{0} {1} {0} {0}", ok.display(), path),
                );
            }
            let run_arg = if name == "run folder" || name == "empty run folder" {
                path.clone()
            } else {
                run.display().to_string()
            };
            let answers = test_root.join("answers");
            fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
            let out = run_sh_bounded(
                &test_root.join("crates/tessera/tests/parity").join(RUN_SHAPE),
                &[
                    "ting",
                    "plain-4",
                    &run_arg,
                    &answers.display().to_string(),
                ],
                &env,
                &test_root,
            );
            assert_eq!(out.code, 2, "{name}: {}{}", out.stdout, out.stderr);
            assert!(out.stderr.contains(&path), "{name}: {}", out.stderr);
            assert!(!answers.exists(), "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
