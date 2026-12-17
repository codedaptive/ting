use super::fixture::{call, ensures};
use super::harness::Harness;
use serde_json::Value;
use builder_protocol::{EnsureOutcome, UnbuiltDirectory};
use shared::{test_repo::{add_worktree, init_repo}, test_support::TempDir};

fn guidance(reply: Value) -> String {
    assert!(reply.get("error").is_none(), "{reply}");
    assert!(reply["result"].get("isError").is_none(), "{reply}");
    reply["result"]["content"][0]["text"].as_str().unwrap().to_owned()
}

#[test]
fn a_first_build_names_the_building_root_without_running_the_tool() {
    let tmp = TempDir::new("first-build");
    let root = tmp.join("plain");
    let inside = root.join("src");
    std::fs::create_dir_all(&inside).unwrap();
    let h = Harness::new(&root, None);
    h.outcome(EnsureOutcome::Building { root: root.to_string_lossy().into_owned() });
    let note = guidance(call(&h.session, &inside));
    assert!(note.contains(&format!("building the index for {}.", root.display())));
    assert!(note.contains("retry Ting"));
    assert_eq!(h.count(), 0);
}

#[test]
fn fieldless_none_finds_the_nearest_git_root_for_main_and_linked_worktree_interiors() {
    let tmp = TempDir::new("ensure-none-git-stat");
    let root = init_repo(&tmp.join("main"));
    let linked = tmp.join("linked");
    add_worktree(&root, &linked);
    assert!(root.join(".git").is_dir());
    assert!(linked.join(".git").is_file());
    let h = Harness::new(&root, None);
    for worktree in [&root, &linked] {
        let inside = worktree.join("src/deep");
        let note = guidance(call(&h.session, &inside));
        assert!(note.contains(&inside.display().to_string()));
        assert!(note.contains(&format!("git worktree ({})", worktree.display())));
    }
    assert_eq!(ensures(&h.builder).len(), 2);
    assert_eq!(h.count(), 0);
}

#[test]
fn a_refusal_or_failed_build_takes_priority_over_worktree_guidance() {
    let tmp = TempDir::new("ensure-unbuilt-notes");
    let root = tmp.join("plain");
    let inside = root.join("src");
    std::fs::create_dir_all(&inside).unwrap();
    let h = Harness::new(&root, None);
    // The empty reason follows the fork's truthiness check and names a failed build, not an empty refusal.
    for reason in [Some("your home directory"), None, Some("")] {
        h.outcome(EnsureOutcome::NoIndex {
            worktree: Some(tmp.join("must-not-win").to_string_lossy().into_owned()),
            unbuilt: Some(UnbuiltDirectory { root: root.to_string_lossy().into_owned(), unsafe_reason: reason.map(str::to_owned) }),
        });
        let note = guidance(call(&h.session, &inside));
        assert!(note.contains(&root.display().to_string()));
        assert!(!note.contains("must-not-win"));
        let expected = reason.filter(|s| !s.is_empty()).unwrap_or("will not retry");
        assert!(note.contains(expected), "{note}");
    }
    assert_eq!(h.count(), 0);
}
