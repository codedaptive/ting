mod integration {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    use ::repo_state::{
        choose_required_chain, choose_required_chain_with_facts, commit_scope_digest,
        commit_scope_digest_with_facts, commit_scope_rules, read_folder_lineage, RequiredChain,
        RequiredStep, Revision, Vcs,
    };
    use ::store::registry::{Registry, StoreState};
    use ::store::{LayerOrigin, NodeReads, StateRead};
    use serde_json::json;

    use crate::builder_service_support::in_process_with;
    use crate::support::{git, temp_tree, write};
    use crate::worktree_real::RecordingVcs;

    #[test]
    fn zit_status_depth_cost_does_not_grow() {
        let tree = temp_tree("status-depth-cost");
        let main = tree.root.join("main");
        write(&main, "main.rs", "pub fn main_marker() {}\n");
        git(&main, &["init", "-q", "-b", "main"]);
        git(&main, &["config", "ccvcslib.trunk", "main"]);
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "main"]);
        let mut roots = vec![main];
        let mut branches = vec!["main".to_owned()];
        let mut commits = vec![Revision(git(&roots[0], &["rev-parse", "HEAD"]))];
        for n in 1..5 {
            let branch = format!("level{n}");
            let root = tree.root.join(&branch);
            git(&roots[n - 1], &["worktree", "add", "-q", "-b", &branch, root.to_str().unwrap(), &branches[n - 1]]);
            git(&roots[0], &["config", &format!("branch.{branch}.ccvcslibparent"), &branches[n - 1]]);
            let file = format!("{branch}.rs");
            write(&root, &file, &format!("pub fn {branch}_marker() {{}}\n"));
            git(&root, &["add", &file]);
            git(&root, &["commit", "-q", "-m", &branch]);
            commits.push(Revision(git(&root, &["rev-parse", "HEAD"])));
            roots.push(root);
            branches.push(branch);
        }

        for n in 1..=2 {
            git(&roots[0], &["branch", &format!("alias{n}"), &branches[n]]);
        }

        let state = tree.root.join("state");
        let (mut wire, jobs, serving) = in_process_with(&state, |options| {
            options.timing.open_wait = Duration::ZERO;
            let watch_options = options.watch_options.clone();
            options.watch_options = std::sync::Arc::new(move || {
                let mut options = watch_options();
                options.watch.probe.env.get_or_insert_with(Default::default)
                    .insert("CCTING_NO_WATCH".into(), "1".into());
                options
            });
        });
        let deadline = Instant::now() + Duration::from_secs(40);
        for depth in [3, 5] {
            let root = &roots[depth - 1];
            let reply = wire.request("ensure", json!({"projectPath": root}));
            assert_eq!(reply["result"]["kind"], "building", "{reply}");
            let end = format!(" job end open {} ", root.display());
            while !jobs.all().iter().any(|line| line.contains(&end)) && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
            assert!(jobs.ended_ok("open", root.to_str().unwrap()), "{:?}", jobs.all());
            let registry = Registry::open(&state).unwrap();
            let graphs = registry.read().unwrap().graphs;
            let identities: Vec<_> = (0..depth - 1).map(|n| {
                let graph = graphs.iter().find(|graph| graph.commit == commits[n].0 && graph.state == StoreState::Published).unwrap();
                if n == 1 || n == 2 {
                    registry.add_graph_branch(graph.graph_id, &format!("alias{n}")).unwrap();
                }
                graph.identity.clone().unwrap()
            }).collect();
            let graphs = registry.read().unwrap().graphs;
            for n in 1..identities.len().min(3) {
                let graph = graphs.iter().find(|graph| graph.identity.as_ref() == Some(&identities[n])).unwrap();
                assert!(graph.branches.contains(&branches[n]));
                assert!(graph.branches.contains(&format!("alias{n}")));
            }
            let fixture = RecordingVcs::default();
            let common = fixture.shared_store(root).unwrap();
            let expected = RequiredChain::Layers {
                head: commits[depth - 1].clone(),
                branch: Some(branches[depth - 1].clone()),
                steps: (0..depth - 1).map(|n| RequiredStep {
                    branch: Some(branches[n].clone()),
                    commit: commits[n].clone(),
                }).collect(),
            };
            let legacy = RecordingVcs::default();
            assert_eq!(choose_required_chain(&legacy, root, None).unwrap(), expected);
            let legacy_digests: Vec<_> = commits[..depth - 1].iter()
                .map(|commit| commit_scope_digest(&legacy, &common, commit)).collect();
            let legacy_counts = BTreeMap::from([
                ("lineage".to_owned(), 1),
                ("merge_base".to_owned(), depth - 2),
                ("ignore_rule_files".to_owned(), depth - 1),
                ("ignore_rule_files_by_role".to_owned(), depth - 1),
                ("working_copy_root".to_owned(), depth - 1),
                ("file_bytes_at_revision".to_owned(), 2 * (depth - 1)),
            ]);
            assert_eq!(legacy.categories(), legacy_counts, "legacy depth {depth}");
            assert_eq!(legacy.count(), if depth == 3 { 12 } else { 24 });

            let mut bases = BTreeMap::new();
            for n in 0..depth - 2 {
                let a = &commits[n + 1];
                let b = &commits[n];
                bases.insert((a.0.clone(), b.0.clone()), fixture.merge_base(root, a, b).unwrap());
            }
            let mut bytes = BTreeMap::new();
            for commit in &commits[..depth - 1] {
                for name in ["ccting.json", ".gitignore"] {
                    let contents = fixture.file_bytes_at_revision(root, commit, name).unwrap();
                    assert!(contents.is_none(), "{name} at {}", commit.0);
                    bytes.insert((commit.0.clone(), name), contents);
                }
            }

            let vcs = RecordingVcs::default();
            let lineage = read_folder_lineage(&vcs, root).unwrap();
            let rules = commit_scope_rules(&vcs, &common);
            let chain = choose_required_chain_with_facts(
                &lineage,
                None,
                |a, b| Ok(bases.get(&(a.0.clone(), b.0.clone())).unwrap().clone()),
                |_, _| panic!("unexpected ancestor lookup"),
            ).unwrap();
            assert_eq!(chain, expected);
            let digests: Vec<_> = commits[..depth - 1].iter().map(|commit| {
                commit_scope_digest_with_facts(&rules, |name| {
                    bytes.get(&(commit.0.clone(), name)).unwrap().clone()
                })
            }).collect();
            assert_eq!(digests, legacy_digests, "depth {depth}");

            let parent_key = format!("branch.{}.ccvcslibparent", branches[depth - 1]);
            git(&roots[0], &["config", &parent_key, "main"]);
            let live_lineage = read_folder_lineage(&fixture, root).unwrap();
            assert_ne!(lineage, live_lineage, "depth {depth}");
            let chain_opens = AtomicUsize::new(0);
            let view = ::builder::open_status_own_layer_with(
                &state, root, None, &vcs, Some(&live_lineage),
                &|| { chain_opens.fetch_add(1, Ordering::SeqCst); },
            ).unwrap().unwrap();
            assert_eq!(chain_opens.load(Ordering::SeqCst), 1, "depth {depth}");
            let waiting = ::builder::open_own_view_with_root_graph(&state, root, None).unwrap().unwrap();
            for (mode, opened) in [("status", &view), ("waiting", &waiting.view)] {
                let StateRead::Read { states, .. } = opened.read_one_state(|_| Ok(())).unwrap() else {
                    panic!("unsettled {mode} depth {depth}");
                };
                assert_eq!(states.len(), depth, "{mode} depth {depth}");
                assert!(matches!(states[0].origin, Some(LayerOrigin::Own { .. })), "{mode} depth {depth}");
                for (state, n) in states[1..].iter().zip((0..depth - 1).rev()) {
                    assert_eq!(state.origin, Some(LayerOrigin::Graph {
                        branch: branches[n].clone(), identity: identities[n].clone(),
                    }), "{mode} depth {depth}");
                }
            }
            for branch in &branches[..depth] {
                let file = format!("{branch}.rs");
                let marker = format!("{branch}_marker");
                assert!(view.nodes_by_file(&file).unwrap().iter().any(|node| node.name == marker), "depth {depth}: {marker}");
            }
            drop(view);
            git(&roots[0], &["config", &parent_key, &branches[depth - 2]]);
            assert_eq!(vcs.categories(), BTreeMap::from([
                ("lineage".to_owned(), 1),
                ("ignore_rule_files".to_owned(), 1),
                ("ignore_rule_files_by_role".to_owned(), 1),
                ("working_copy_root".to_owned(), 1),
            ]), "optimized depth {depth}");
            assert_eq!(fixture.categories(), BTreeMap::from([
                ("lineage".to_owned(), 1),
                ("shared_store".to_owned(), 1),
                ("merge_base".to_owned(), depth - 2),
                ("file_bytes_at_revision".to_owned(), 2 * (depth - 1)),
            ]), "pre-read fixture depth {depth}");
        }
        wire.close();
        serving.join().unwrap();
    }
}
