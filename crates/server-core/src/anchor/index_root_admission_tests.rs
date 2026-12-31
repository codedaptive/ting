// codechi:test rit
use super::{index_root_admission, resolve_repo_anchor};
use ::shared::test_repo::add_worktree;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;

#[test]
fn admits_the_repository_and_its_worktrees_and_refuses_the_directory_above_and_other_repositories()
{
    let tmp = TempDir::new("admit-repo");
    let repo = init_repo(&tmp.join("outer/repo"));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    let other = init_repo(&tmp.join("other"));
    let anchor = resolve_repo_anchor(&repo);
    assert_eq!(index_root_admission(&anchor, &repo), None);
    assert_eq!(index_root_admission(&anchor, &wt), None);
    for root in [tmp.join("outer"), other, tmp.path.clone()] {
        let refusal = index_root_admission(&anchor, &root).expect("refused");
        assert!(refusal.contains(&repo.display().to_string()), "{refusal}");
        assert!(
            refusal.contains(&format!("is at {},", root.display())),
            "{refusal}"
        );
        assert!(
            refusal.ends_with("Use your built-in tools (Read/Grep/Glob) for this code."),
            "{refusal}"
        );
    }
}

#[test]
fn outside_a_repository_the_launch_directory_and_its_subtree_are_admitted() {
    let tmp = TempDir::new("admit-plain");
    let launch = tmp.join("outer/workspace");
    std::fs::create_dir_all(launch.join("svc")).unwrap();
    let anchor = resolve_repo_anchor(&launch);
    assert_eq!(index_root_admission(&anchor, &launch), None);
    assert_eq!(index_root_admission(&anchor, &launch.join("svc")), None);
    let refusal = index_root_admission(&anchor, &tmp.join("outer")).expect("refused");
    assert!(refusal.contains(&launch.display().to_string()), "{refusal}");
}
