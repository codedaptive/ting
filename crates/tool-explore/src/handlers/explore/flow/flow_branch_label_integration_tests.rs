// codechi:test zit
use super::super::rendering::explore_render_fixture_tests::{edge, sym};
use super::flow_branch_label;
use ::shared::{EdgeKind, Language};
use ::tool_support::project::test_project::{file_record, TestProject};

#[test]
fn layered_unknown_flow_branch_label_uses_the_view() {
    use ::repo_state::Vcs;
    let path = "outside/a.ts";
    let mut caller = sym("alpha", 1, 5);
    caller.file_path = path.into();
    let base = TestProject::with_rows("branch-view-base", &[caller.clone()], &[], &[file_record(path, Language::Typescript, 1)], false);
    let top = ::shared::test_support::TempDir::new("branch-view-top");
    std::fs::create_dir_all(top.path.join("outside")).unwrap();
    std::fs::create_dir_all(top.path.join("inside")).unwrap();
    std::fs::write(top.path.join(path), "function alpha() {\n if (ready) {\n  run();\n }\n}").unwrap();
    std::fs::write(top.path.join("inside/b.ts"), "function inside() {}\n").unwrap();
    for args in [
        &["init", "-q"][..],
        &["add", "outside/a.ts", "inside/b.ts"],
        &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", "fixture"],
        &["sparse-checkout", "set", "inside"],
    ] {
        let output = std::process::Command::new("git").current_dir(&top.path).env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null").args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
    }
    std::fs::create_dir_all(top.path.join("outside")).unwrap();
    std::fs::write(top.path.join(path), "function alpha() {\n if (diskOnly) {\n  run();\n }\n}").unwrap();
    let layer = ::store::LayeredStore::create(
        &::store::location::database_path(&top.path),
        Box::new(::store::Store::open_reader(&::store::location::database_path(base.root())).unwrap()),
    ).unwrap();
    drop(layer);
    let project = ::tool_support::project::IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    let patterns = top.path.join(".git/info/sparse-checkout");
    std::fs::remove_file(&patterns).unwrap();
    std::fs::create_dir(&patterns).unwrap();
    let vcs = ::shared::git::default_vcs();
    assert!(vcs.working_copy_root(&top.path).is_ok());
    assert!(vcs.sparse_leaves_out(&top.path, path).is_err());
    assert!(vcs.revision(&top.path).is_ok());
    let mut call = edge("alpha", "run", EdgeKind::Calls);
    call.line = Some(3);
    call.column = Some(2);
    assert_eq!(flow_branch_label(&project, &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), &top.path), &caller, &call).unwrap(), "ready");
}

#[test]
fn flow_branch_label_returns_an_empty_label_for_a_caller_left_out_by_flat_sparse_checkout() {
    let path = "outside/a.ts";
    let mut caller = sym("alpha", 1, 5);
    caller.file_path = path.into();
    let fixture = TestProject::with_rows(
        "branch-flat-sparse",
        std::slice::from_ref(&caller),
        &[],
        &[file_record(path, Language::Typescript, 1)],
        false,
    );
    fixture.sparse_checkout(
        &[
            ("inside/b.ts", "export function run() {}"),
            (path, "function alpha() {\n if (ready) {\n  run();\n }\n}"),
        ],
        "inside",
    );
    assert!(!fixture.root().join(path).exists());
    let mut call = edge("alpha", "run", EdgeKind::Calls);
    call.line = Some(3);
    call.column = Some(2);
    assert_eq!(
        flow_branch_label(&fixture.open(), &::tool_support::folder::sparse_top_of(&::shared::git::default_vcs(), fixture.root()), &caller, &call),
        Ok(String::new())
    );
}
