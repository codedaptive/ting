// codechi:test rit
//! Session focus mapping over real repositories and indexes.
use std::path::Path;
use std::process::Command;

use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::store::{Store, StoreBatch};
use ::tool_support::handlers::focus::{focus_prefixes_of_call, SESSION_FOCUS_ARG};
use ::tool_support::project::IndexedProject;
use serde_json::json;

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(root)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

fn focus_case(root: &str, focus: &[&str], expected: Option<&[&str]>, linked: bool, symlinks: bool) {
    let dir = TempDir::new("focus-prefixes");
    let main = dir.path.join("main");
    std::fs::create_dir(&main).unwrap();
    git(&main, &["init", "-q"]);
    std::fs::write(main.join("seed"), "seed\n").unwrap();
    git(&main, &["add", "seed"]);
    git(&main, &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"]);
    if linked {
        git(&main, &["worktree", "add", "-q", "-b", "linked", dir.path.join("linked").to_str().unwrap()]);
        std::fs::create_dir_all(dir.path.join("linked/sub")).unwrap();
    }
    std::fs::create_dir_all(main.join("sub/inner")).unwrap();
    #[cfg(unix)]
    if symlinks {
        use std::os::unix::fs::symlink;
        std::fs::create_dir(main.join("real")).unwrap();
        symlink(main.join("real"), main.join("alias")).unwrap();
        symlink("/", main.join("outside")).unwrap();
    }
    #[cfg(not(unix))]
    let _ = symlinks;

    let index_root = if root == "linked/sub" { dir.path.join(root) } else { main.join(root) };
    let writer = Store::open_writer(&database_path(&index_root)).unwrap();
    writer.write_batch(&StoreBatch::default()).unwrap();
    writer.close().unwrap();
    let project = IndexedProject::open(&index_root).unwrap();
    let args = json!({(SESSION_FOCUS_ARG): focus}).as_object().unwrap().clone();
    let expected = expected.map(|values| values.iter().map(|s| s.to_string()).collect());
    assert_eq!(focus_prefixes_of_call(&project, &args, false), expected);
}

macro_rules! cases {
    ($($name:ident: ($root:expr, $focus:expr, $expected:expr, $linked:expr, $symlinks:expr)),+ $(,)?) => {
        $(#[test] fn $name() { focus_case($root, $focus, $expected, $linked, $symlinks); })+
    };
}

cases!(
    no_focus: ("", &[], None, false, false),
    union_dedup: ("", &["src/", "lib", "src"], Some(&["src", "lib"]), false, false),
    dot: ("", &["."], None, false, false),
    disjoint: ("sub", &["src"], Some(&[]), false, false),
    ancestor: ("sub/inner", &["sub"], None, false, false),
    nested: ("sub", &["sub/inner"], Some(&["inner"]), false, false),
    main_worktree: ("sub", &["sub/only"], Some(&["only"]), true, false),
    linked_worktree: ("linked/sub", &["sub/only"], Some(&["only"]), true, false),
);

#[cfg(unix)]
cases!(
    symlink_missing_tail: ("", &["alias/missing"], Some(&["real/missing"]), false, true),
    symlink_index_root: ("alias", &["real/missing"], Some(&["missing"]), false, true),
    external_link: ("", &["outside"], None, false, true),
    external_link_with_internal: ("", &["outside", "real"], Some(&["real"]), false, true),
);
