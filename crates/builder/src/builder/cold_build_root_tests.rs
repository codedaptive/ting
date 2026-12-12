// codechi:test rit
//! Tests of `cold_build_root`. They run git and use a real service state folder, so they are integration tests.

mod integration {
    use super::super::builder_test_support::default_key;
    use std::path::Path;
    use std::process::Command;
    use std::sync::Arc;

    use super::super::builder_test_support::idle_shared_with;
    use super::super::cold_build_root::cold_build_root;
    use super::super::root_key::root_key;
    use super::super::EnsureOutcome;
    use crate::{BuildSize, JobKind};
    use ::repo_state::git::temp_dir;
    use ::store::location::database_path;

    /// Makes `root` a git repository with no commit.
    fn git_init(root: &Path) {
        let status = Command::new("git").args(["init", "-q"]).current_dir(root).status().unwrap();
        assert!(status.success(), "git init in {}", root.display());
    }

    #[test]
    fn zit_cold_build_root_refuses_an_unsafe_root_and_queues_an_admitted_one() {
        let rows: [(&str, fn(&Path), bool, fn(String) -> EnsureOutcome, bool); 3] = [
            ("git home", git_init, true, |root| EnsureOutcome::NoIndex { worktree: Some(root), unbuilt: None }, false),
            ("plain root", |_| {}, false, |root| EnsureOutcome::Building { root }, true),
            (
                "few files",
                |root| {
                    for name in ["a.rs", "b.rs", "c.rs"] {
                        std::fs::write(root.join(name), "").unwrap();
                    }
                },
                false,
                |root| EnsureOutcome::Building { root },
                true,
            ),
        ];
        let mut failed = Vec::new();
        for (row, (name, setup, at_home, answer, queued)) in rows.into_iter().enumerate() {
            let root = temp_dir(&format!("cold-build-root-{row}"));
            let elsewhere = temp_dir(&format!("cold-build-root-home-{row}"));
            setup(&root);
            let home = if at_home { &root } else { &elsewhere }.to_path_buf();
            let shared = idle_shared_with(&format!("cold-build-root-{row}"), |options| {
                options.home = Some(home);
                options.env = Arc::new(|_: &str| None);
            })
            .0;
            let key = root_key(&root);
            let had_index = database_path(&root).is_file();
            let want = answer(key.clone());
            let got = cold_build_root(&shared, &root, default_key(&key), false, false);
            let state = shared.lock();
            let cold_builds: Vec<_> = state
                .queue
                .state()
                .waiting
                .iter()
                .filter(|job| job.kind == JobKind::ColdBuild)
                .map(|job| job.size)
                .collect();
            let have = (got, cold_builds, state.building.contains(&default_key(&key)), database_path(&root).is_file());
            let want = (want, vec![BuildSize::Small; usize::from(queued)], queued, had_index);
            if have != want {
                failed.push(format!("{name}: expected (answer, cold builds, building, index) {want:?}, got {have:?}"));
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }
}
