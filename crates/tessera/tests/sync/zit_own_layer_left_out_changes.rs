// codechi:test zit

use std::path::Path;

use ::index::overlay::catch_up_overlay;
use ::index::{index_repo, NoSearchSink};
use ::repo_state::{has_no_chain, GitVcs, Vcs};
use ::source_files::{hash_content, indexed_text, BoundedSource, SourceStat};
use ::store::Store;

use crate::support::{git, options, temp_tree, write};

fn head_hash(vcs: &GitVcs, root: &Path) -> String {
    let head = vcs.revision(root).unwrap();
    let bytes = vcs.file_bytes_at_revision(root, &head, "outside/b.rs").unwrap().unwrap();
    let source = BoundedSource {
        stat: SourceStat { size: bytes.len().try_into().unwrap(), modified_at: 0 },
        bytes: Some(bytes),
    };
    hash_content(&indexed_text("outside/b.rs", &source).unwrap())
}

fn check_rows(layer: &Store, stage: &str, expected_hash: &str, later: bool, failures: &mut Vec<String>) {
    let changed = layer.file_by_path("outside/b.rs").unwrap().map(|record| record.content_hash);
    let rows = [
        ("changed HEAD hash", changed.as_deref() == Some(expected_hash), format!("{changed:?}")),
        ("first added path", layer.file_by_path("outside/new.rs").unwrap().is_some(), String::new()),
        ("first deleted path", layer.file_by_path("outside/gone.rs").unwrap().is_none(), String::new()),
    ];
    for (name, passed, actual) in rows {
        if passed {
            eprintln!("PASS: {stage}: {name}");
        } else {
            failures.push(format!("{stage}: {name}, actual {actual}"));
        }
    }
    if later {
        for (name, passed) in [
            ("second added path", layer.file_by_path("outside/next.rs").unwrap().is_some()),
            ("second deleted path", layer.file_by_path("outside/later.rs").unwrap().is_none()),
        ] {
            if passed {
                eprintln!("PASS: {stage}: {name}");
            } else {
                failures.push(format!("{stage}: {name}"));
            }
        }
    }
}

fn exercise(linked: bool) {
    let tree = temp_tree(if linked { "own-left-out-wuji" } else { "own-left-out-git" });
    let main = tree.root.join("main");
    for (path, text) in [
        ("inside/a.rs", "pub fn inside() {}\n"),
        ("outside/b.rs", "pub fn main_b() {}\n"),
        ("outside/gone.rs", "pub fn gone() {}\n"),
        ("outside/later.rs", "pub fn later() {}\n"),
    ] {
        write(&main, path, text);
    }
    git(&main, &["init", "-q", "-b", "main"]);
    git(&main, &["config", "ccvcslib.trunk", "main"]);
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "main"]);
    let vcs = GitVcs::default();
    let main_hash = head_hash(&vcs, &main);
    let base = Store::open_writer(&tree.root.join("base.db")).unwrap();
    assert!(index_repo(&main, &base, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(base.file_by_path("outside/b.rs").unwrap().unwrap().content_hash, main_hash);
    for path in ["outside/gone.rs", "outside/later.rs"] {
        assert!(base.file_by_path(path).unwrap().is_some(), "main must hold {path}");
    }

    let root = if linked {
        let root = tree.root.join("layer");
        git(&main, &["worktree", "add", "-q", "-b", "layer", root.to_str().unwrap(), "main"]);
        git(&main, &["config", "branch.layer.ccvcslibparent", "main"]);
        root
    } else {
        git(&main, &["checkout", "-q", "-b", "feature"]);
        git(&main, &["config", "branch.feature.ccvcslibparent", "main"]);
        main.clone()
    };
    assert_eq!(has_no_chain(&vcs, &root).unwrap(), false);
    write(&root, "outside/b.rs", "pub fn first_head_b() {}\n");
    write(&root, "outside/new.rs", "pub fn first_added() {}\n");
    git(&root, &["rm", "-q", "outside/gone.rs"]);
    git(&root, &["add", "outside/b.rs", "outside/new.rs"]);
    git(&root, &["commit", "-q", "-m", "first changes"]);
    git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
    for path in ["outside/b.rs", "outside/new.rs", "outside/gone.rs", "outside/later.rs"] {
        assert!(!root.join(path).exists(), "{path} must be outside the cone");
    }

    let mut failures = Vec::new();
    let layer_path = tree.root.join("layer.db");
    let open_base = || Ok(Box::new(Store::open_reader(base.path()).unwrap()) as Box<dyn ::store::OverlayBase>);
    let first_hash = head_hash(&vcs, &root);
    assert_ne!(first_hash, main_hash, "first HEAD must differ from main");
    let (layer, built) = catch_up_overlay(&layer_path, &open_base, &vcs, &root, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(built.is_some_and(|result| result.success), "own-layer build must succeed");
    check_rows(&layer, "build", &first_hash, false, &mut failures);
    drop(layer);

    write(&root, "outside/b.rs", "pub fn second_head_b() {}\n");
    write(&root, "outside/next.rs", "pub fn second_added() {}\n");
    git(&root, &["rm", "-q", "--sparse", "outside/later.rs"]);
    git(&root, &["add", "--sparse", "outside/b.rs", "outside/next.rs"]);
    git(&root, &["commit", "-q", "-m", "second changes"]);
    git(&root, &["sparse-checkout", "reapply"]);
    for path in ["outside/b.rs", "outside/new.rs", "outside/gone.rs", "outside/later.rs", "outside/next.rs"] {
        assert!(!root.join(path).exists(), "{path} must remain outside the cone");
    }
    let second_hash = head_hash(&vcs, &root);
    assert_ne!(second_hash, main_hash, "second HEAD must differ from main");
    assert_ne!(second_hash, first_hash, "catch-up must see a new HEAD");
    let (layer, caught_up) = catch_up_overlay(&layer_path, &open_base, &vcs, &root, &options(&vcs), &mut |_| {}, None).unwrap();
    if !caught_up.is_some_and(|result| result.success) {
        failures.push("catch-up did not run successfully".into());
    }
    check_rows(&layer, "catch-up", &second_hash, true, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn zit_git_sparse_own_layer_build_and_catch_up_use_head_for_left_out_changes() {
    exercise(false);
}

#[test]
fn zit_wuji_own_layer_build_and_catch_up_use_head_for_left_out_changes() {
    exercise(true);
}
