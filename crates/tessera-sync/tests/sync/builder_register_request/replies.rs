use super::*;

pub(super) fn refusal_cases(cases: &mut crate::Cases) {
    for (name, scenario) in [
        ("missing_base", "missing"),
        ("another_kind", "kind"),
        ("another_base", "base"),
    ] {
        cases.check(name, move || {
            let f = Fixture::new(&format!("register-refusal-{scenario}"));
            let guard = f.client(None);
            let client = guard.client.as_ref().unwrap();
            let _hang = held(client, &f);
            let missing = f.tree.root.join("missing");
            let other = f.tree.root.join("other");
            let (base, kind, expected) = if scenario == "missing" {
                (missing.to_str().unwrap(), ProjectKind::Overlay, "does not exist".to_owned())
            } else {
                client.register(f.root(), f.base(), ProjectKind::Overlay).unwrap();
                if scenario == "base" {
                    git(&f.base, &["worktree", "add", "-q", "--detach", other.to_str().unwrap(), "HEAD"]);
                }
                (if scenario == "base" { other.to_str().unwrap() } else { f.base() },
                 if scenario == "kind" { ProjectKind::Index } else { ProjectKind::Overlay },
                 format!("{} is registered as an overlay over {}", f.root(), f.base()))
            };
            let layer_file = layer_path(&f.state, f.root());
            let layer_before = std::fs::read(&layer_file).ok();
            let before = if layer_before.is_some() { snapshot(&f.overlay()) }
                else { snapshot(&Store::open_reader(&database_path(&f.root)).unwrap()) };
            let nonce_before = read_seed_nonce(&f.root, None);
            let err = client.register(f.root(), base, kind).unwrap_err();
            match err {
                WatchSyncError::Failed(message) => assert!(message.contains(&expected), "{message}"),
                other => panic!("expected registry refusal, got {other:?}"),
            }
            assert_eq!(std::fs::read(layer_file).ok(), layer_before);
            let after = if layer_before.is_some() { snapshot(&f.overlay()) }
                else { snapshot(&Store::open_reader(&database_path(&f.root)).unwrap()) };
            assert_eq!(after, before);
            assert_eq!(read_seed_nonce(&f.root, None), nonce_before);
        });
    }
}

pub(super) fn nested_index_layer_cases(cases: &mut crate::Cases) {
    for (name, auto_seed, kind, under_overlay) in [
        ("zit_an_index_layer_nested_seed_off", false, ProjectKind::Index, false),
        ("zit_an_index_layer_nested_seed_on", true, ProjectKind::Index, false),
        ("zit_an_index_layer_nested_under_overlay_seed_on", true, ProjectKind::Index, true),
        ("zit_an_overlay_layer_nested_seed_off", false, ProjectKind::Overlay, false),
    ] {
        cases.check(name, move || {
            let tree = temp_tree(name);
            let base = tree.root.join("base");
            write(&base, "a.rs", "pub fn base_marker() {}\n");
            git(&base, &["init", "-q"]);
            git(&base, &["add", "."]);
            git(&base, &["commit", "-q", "-m", "base"]);
            let base = std::fs::canonicalize(base).unwrap();
            let vcs = ::repo_state_git::GitVcs::default();
            let store = Store::open_writer(&database_path(&base)).unwrap();
            let opts = ::index_types::IndexOptions { git: Some(&vcs), ..Default::default() };
            assert!(::index_build::index_repo(&base, &store, &opts, &mut ::index_search::NoSearchSink, &mut |_| {}, None).unwrap().success);
            store.close().unwrap();
            let state = tree.root.join("state");
            let parent = if under_overlay {
                let overlay = tree.root.join("overlay");
                git(&base, &["worktree", "add", "-q", "--detach", overlay.to_str().unwrap(), "HEAD"]);
                let overlay = std::fs::canonicalize(overlay).unwrap();
                register_project(&state, &overlay, &RegisterOptions {
                    base: Some(base.to_str().unwrap().into()),
                    kind: Some(ProjectKind::Overlay),
                    ..Default::default()
                }).unwrap();
                assert!(!database_path(&overlay).exists());
                overlay
            } else {
                base.clone()
            };
            let root = parent.join(".worktrees/layer");
            git(&base, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
            let root = std::fs::canonicalize(root).unwrap();
            let root_str = root.to_str().unwrap();
            register_project(&state, &root, &RegisterOptions {
                base: Some(base.to_str().unwrap().into()),
                kind: Some(kind),
                ..Default::default()
            }).unwrap();
            let layer = project_layer_of(&state, &root).unwrap();
            assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()),
                (root_str, kind, base.to_str().unwrap()));
            assert!(!database_path(&root).exists());

            let gate = tree.root.join("release-cold-build");
            let mut options = client_options(&state, Duration::from_secs(20));
            options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
            options.envs.push(("CCTING_BUILDER_PROCESS_TEST_COLD_BUILD_GATE".into(), gate.clone().into()));
            if !auto_seed {
                options.envs.push(("CCTING_NO_AUTO_SEED".into(), "1".into()));
            }
            let guard = TestClient::start(options);
            let client = guard.client.as_ref().unwrap();
            let _hang = hang_guard(client.pid().unwrap());
            let expected = if kind == ProjectKind::Overlay {
                // With seeding off, even a first overlay build is not automatic; without a database it answers none.
                EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
            } else if auto_seed {
                EnsureOutcome::Building { root: root_str.into() }
            } else {
                EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
            };
            assert_eq!(client.ensure(root_str, None), expected);
            if auto_seed {
                std::fs::write(&gate, "").unwrap();
                ready(client, root_str);
                client.caught_up(root_str);
                assert!(wait_until(|| job_ended_ok(&state, "cold-build", root_str)), "{:?}", builder_log(&state));
                assert!(database_path(&root).exists());
            }
            assert!(!builder_log(&state).iter().any(|line|
                line.contains(&format!(" job start seed {root_str}"))));
            if kind == ProjectKind::Overlay {
                assert!(!builder_log(&state).iter().any(|line|
                    line.contains(&format!(" job start open {root_str}"))
                        || line.contains(&format!(" job start cold-build {root_str}"))));
            }
        });
    }
}
