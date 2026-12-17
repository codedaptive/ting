use shared::{test_repo::{add_worktree, git}, test_support::TempDir};
use std::{fs, path::Path};
use vcs_contract::{contract, Scenario};
use vcs_steps::Step;

fn disk(root: &Path, step: Step<'_, ccvcslib::VcsError>) {
    match step {
        Step::Write(p, text) => {
            let file = root.join(p);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        Step::Remove(p) => fs::remove_file(root.join(p)).unwrap(),
        Step::Ignore(p) => fs::write(root.join(".git/test-repo-excludes"), format!("{p}/\n")).unwrap(),
        Step::LeaveOut(p) => {
            git(root, &["update-index", "--skip-worktree", p]);
            fs::remove_file(root.join(p)).unwrap();
        }
        Step::Link(path) => add_worktree(root, path),
        Step::Tag(name) => git(root, &["tag", name]),
        Step::Orphan => git(root, &["checkout", "-q", "--orphan", "other"]),
        Step::BrokenMarker => fs::write(root.join(".git"), "broken").unwrap(),
        _ => panic!("unexpected checkout event"),
    }
}

#[test]
fn real_git() {
    let tmp = TempDir::new("vcs-contract");
    let init = |root: &Path| {
        fs::create_dir_all(root).unwrap();
        git(root, &["init", "-q", "-b", "main"]);
    };
    fs::create_dir(tmp.join("broken")).unwrap();
    fs::create_dir(tmp.join("edits")).unwrap();
    contract(&shared_git::default_vcs(), &tmp, Scenario::Checkout { init: &init, apply: &disk });
}
