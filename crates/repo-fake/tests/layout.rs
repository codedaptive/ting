use repo_api::*;
use repo_fake::FakeRepo;
use std::path::Path;

#[test]
fn paths() {
    let base = Path::new("fixtures");
    let main = base.join("main");
    let linked = base.join("linked");
    let mut repo = FakeRepo::default();
    repo.links.insert(base.into(), Ok(WorktreeLink::Absent));
    repo.links.insert(main.clone(), Ok(WorktreeLink::Folder));
    repo.links.insert(base.join("broken"), Ok(WorktreeLink::Unknown));
    repo.links.insert(
        linked.clone(),
        Ok(WorktreeLink::Linked {
            admin: main.join(".git/worktrees/linked"),
            common: Some(main.join(".git")),
        }),
    );
    repo.watches.insert(main.clone(), Ok(vec![main.join(".git/HEAD")]));
    repo.watches
        .insert(base.into(), Err(RepoError::Failed("no checkout".into())));
    for (path, root) in [(main.join("README.md"), &main), (linked.join("src/new/file"), &linked)] {
        repo.roots.insert(path.clone(), root.clone());
        repo.markers.insert(path.clone(), root.clone());
        repo.stores.insert(path, main.join(".git"));
    }
    repo_contract::paths(&repo, base);
}

#[test]
fn worktrees_and_distance() {
    let base = Path::new("fixtures");
    let main = base.join("main");
    let linked = base.join("linked");
    let mut repo = FakeRepo::default();
    repo.trees.insert(
        linked.join("missing"),
        vec![
            GitWorktreeEntry {
                path: main.clone(),
                head: Some("a".into()),
            },
            GitWorktreeEntry {
                path: linked.clone(),
                head: Some("b".into()),
            },
        ],
    );
    repo.store_roots.insert(main.join(".git"), vec![main, linked]);
    repo.distances.insert(("a".into(), "b".into()), 1);
    repo.distances.insert(("b".into(), "b".into()), 0);
    repo_contract::distance(&repo, "a", "b");
    repo_contract::worktrees(&repo, base, "a", "b");
}

#[test]
fn layout() {
    let base = Path::new("fixtures");
    let main = base.join("main");
    let linked = base.join("linked");
    let inner = main.join("inner");
    let store = main.join(".git");
    let mut repo = FakeRepo::default();
    repo.nested.insert(
        (inner.clone(), main.clone()),
        NestedVerdict::Nested(NestedRepository {
            root: inner,
            rel_path: "inner".into(),
        }),
    );
    repo.nested
        .insert((main.clone(), main.clone()), NestedVerdict::NotNested);
    repo.mismatches.insert(
        (linked.clone(), main.clone()),
        WorktreeIndexMismatch {
            worktree_root: linked.clone(),
            index_root: main.clone(),
        },
    );
    repo.locations.insert(
        (linked.clone(), Some(base.into())),
        LocatedRepository {
            common_dir: store.clone(),
            from_git_file: true,
        },
    );
    repo.locations.insert(
        (main, Some(store.clone())),
        LocatedRepository {
            common_dir: store,
            from_git_file: false,
        },
    );
    repo.listings
        .insert((linked.clone(), vec![linked.clone()]), ListingVerdict::Listed);
    repo.listings.insert((linked, vec![]), ListingVerdict::NotListed);
    repo_contract::layout(&repo, base);
}

#[test]
fn index_changes() {
    let root = Path::new("index");
    let counts = PendingChangeCounts {
        added: 1,
        modified: 1,
        removed: 1,
    };
    let mut reader = FakeRepo::default();
    reader.counts.insert(root.into(), Ok(counts));
    reader.measurements.insert(root.into(), Ok(Some(counts)));
    let mut expired = FakeRepo::default();
    expired.counts.insert(root.into(), Ok(counts));
    expired.measurements.insert(root.into(), Ok(None));
    repo_contract::index_changes(&reader, &expired, root);
}
