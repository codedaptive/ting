// codechi:test zit
use std::path::Path;

use ::index::overlay::{catch_up_overlay, sync_current_overlay, REQUIRED_CHAIN_KEY};
use ::index::{index_repo, NoSearchSink};
use ::repo_state::{choose_required_chain, GitVcs, RequiredChain, RequiredStep, Revision};
use ::store::Store;

use crate::support::{git, options, temp_tree, write};

fn commit(root: &Path, name: &str) -> Revision {
    write(root, &format!("{name}.rs"), &format!("pub fn {name}() {{}}\n"));
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", name]);
    Revision(git(root, &["rev-parse", "HEAD"]))
}

fn layers(head: Revision, branch: &str, steps: Vec<(&str, Revision)>) -> RequiredChain {
    RequiredChain::Layers {
        head,
        branch: Some(branch.into()),
        steps: steps.into_iter().map(|(branch, commit)| RequiredStep {
            branch: Some(branch.into()),
            commit,
        }).collect(),
    }
}

fn run_chain_case(case: &str) {
    let tree = temp_tree(case);
    let root = &tree.root;
    let vcs = GitVcs::default();
    if case == "flat" {
        assert!(root.ancestors().all(|p| !p.join(".git").exists()), "temp folder is inside a repository");
        assert_eq!(choose_required_chain(&vcs, root, None).unwrap(), RequiredChain::Flat);
        return;
    }
    git(root, &["init", "-q", "-b", "main"]);
    if case == "unborn" {
        assert_eq!(choose_required_chain(&vcs, root, None).unwrap(), RequiredChain::OwnLayer);
        return;
    }
    git(root, &["config", "ccvcslib.trunk", "main"]);
    let m1 = commit(root, "m1");
    if case == "one layer" {
        assert_eq!(choose_required_chain(&vcs, root, None).unwrap(), RequiredChain::OwnLayer);
        return;
    }
    if case == "three layers" {
        git(root, &["checkout", "-q", "-b", "zone"]);
        git(root, &["config", "branch.zone.ccvcslibparent", "main"]);
        let z1 = commit(root, "z1");
        git(root, &["checkout", "-q", "-b", "request"]);
        git(root, &["config", "branch.request.ccvcslibparent", "zone"]);
        let r1 = commit(root, "r1");
        git(root, &["checkout", "-q", "main"]);
        commit(root, "m2");
        git(root, &["checkout", "-q", "zone"]);
        commit(root, "z2");
        git(root, &["checkout", "-q", "request"]);
        assert_eq!(choose_required_chain(&vcs, root, None).unwrap(), layers(r1, "request", vec![("main", m1), ("zone", z1)]));
        return;
    }
    git(root, &["checkout", "-q", "-b", "feature"]);
    git(root, &["config", "branch.feature.ccvcslibparent", "main"]);
    let f1 = commit(root, "f1");
    git(root, &["checkout", "-q", "main"]);
    let m2 = commit(root, "m2");
    git(root, &["checkout", "-q", "feature"]);
    let mut before = choose_required_chain(&vcs, root, None).unwrap();
    assert_eq!(before, layers(f1.clone(), "feature", vec![("main", m1.clone())]));
    if case == "first set" {
        return;
    }
    if case == "merge parent" || case == "drop required" {
        git(root, &["merge", "-q", "--no-ff", "main", "-m", "merge main"]);
        let merged = Revision(git(root, &["rev-parse", "HEAD"]));
        let after = choose_required_chain(&vcs, root, Some(&before)).unwrap();
        assert_eq!(after, layers(merged, "feature", vec![("main", m2)]));
        if case == "merge parent" {
            return;
        }
        before = after;
        git(root, &["reset", "--hard", &f1.0]);
        assert_eq!(choose_required_chain(&vcs, root, Some(&before)).unwrap(), layers(f1, "feature", vec![("main", m1)]));
        return;
    }
    if case == "parent moves and rewrites" {
        git(root, &["checkout", "-q", "main"]);
        commit(root, "m3");
        git(root, &["checkout", "-q", "feature"]);
        assert_eq!(choose_required_chain(&vcs, root, Some(&before)).unwrap(), layers(f1.clone(), "feature", vec![("main", m1.clone())]));
        let f2 = commit(root, "f2");
        let after = choose_required_chain(&vcs, root, Some(&before)).unwrap();
        assert_eq!(after, layers(f2.clone(), "feature", vec![("main", m1.clone())]));
        git(root, &["checkout", "-q", "main"]);
        write(root, "m3.rs", "pub fn rewritten() {}\n");
        git(root, &["add", "m3.rs"]);
        git(root, &["commit", "-q", "--amend", "-m", "rewritten"]);
        git(root, &["checkout", "-q", "feature"]);
        assert_eq!(choose_required_chain(&vcs, root, Some(&after)).unwrap(), layers(f2, "feature", vec![("main", m1)]));
        return;
    }
    if case == "sibling joins" {
        git(root, &["checkout", "-q", "-b", "sibling"]);
        commit(root, "s1");
        git(root, &["checkout", "-q", "main"]);
        git(root, &["merge", "-q", "--no-ff", "sibling", "-m", "join sibling"]);
        git(root, &["checkout", "-q", "feature"]);
    }
    let f2 = commit(root, "f2");
    assert_eq!(choose_required_chain(&vcs, root, Some(&before)).unwrap(), layers(f2, "feature", vec![("main", m1)]));
}

#[test]
fn zit_required_chain_moves_only_on_the_folder_s_own_events() {
    let cases = ["first set", "three layers", "merge parent", "drop required", "own commit", "parent moves and rewrites", "sibling joins", "flat", "one layer", "unborn"];
    let mut failed = Vec::new();
    for case in cases {
        if std::panic::catch_unwind(|| run_chain_case(case)).is_err() {
            eprintln!("FAIL: {case}");
            failed.push(case);
        } else {
            eprintln!("PASS: {case}");
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn zit_catch_up_records_the_required_chain_in_the_own_layer() {
    let tree = temp_tree("required-chain-catch-up");
    let root = tree.root.join("base");
    write(&root, "base.rs", "pub fn base() {}\n");
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "ccvcslib.trunk", "main"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let base_commit = Revision(git(&root, &["rev-parse", "HEAD"]));
    let vcs = GitVcs::default();
    let base = Store::open_writer(&tree.root.join("base.db")).unwrap();
    assert!(index_repo(&root, &base, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let worktree = tree.root.join("feature");
    git(&root, &["worktree", "add", "-q", "-b", "feature", worktree.to_str().unwrap()]);
    git(&root, &["config", "branch.feature.ccvcslibparent", "main"]);
    let first = commit(&worktree, "f1");
    let db = tree.root.join("layer.db");
    let (layer, result) = catch_up_overlay(&db, &|| Ok(Box::new(Store::open_reader(base.path()).unwrap())), &vcs, &worktree, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.unwrap().success);
    let record = layer.own_metadata(REQUIRED_CHAIN_KEY).unwrap().unwrap();
    assert_eq!(RequiredChain::from_record(&record), Some(layers(first, "feature", vec![("main", base_commit.clone())])));
    commit(&root, "m2");
    let second = commit(&worktree, "f2");
    assert!(sync_current_overlay(&layer, &vcs, &worktree, None, &options(&vcs), None).unwrap().success);
    let record = layer.own_metadata(REQUIRED_CHAIN_KEY).unwrap().unwrap();
    assert_eq!(RequiredChain::from_record(&record), Some(layers(second, "feature", vec![("main", base_commit)])));
}
