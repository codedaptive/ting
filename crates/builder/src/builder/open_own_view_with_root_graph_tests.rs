// codechi:test zit
use super::builder_test_support::{layered_repo, repo, service, write};
use super::{open_own_layer, open_own_view_with_root_graph};

mod integration {
    use super::*;
    use super::super::ensure_root::ensure_root;
    use ::repo_state::git::temp_dir;
    use ::shared::test_repo::git;
    use ::store::location::{graph_file_path, index_dir_in};
    use ::store::registry::{Registry, StoreState};
    use ::store::{LayerOrigin, NodeReads, StoreError};
    use std::path::Path;
    use std::process::Command;

    fn answer<T>(opened: Option<Result<T, StoreError>>) -> String {
        match opened {
            None => "none".into(),
            Some(Ok(_)) => "open".into(),
            Some(Err(StoreError::NoIndex { path })) => format!("no index at {}", path.display()),
            Some(Err(error)) => format!("failed: {error}"),
        }
    }

    fn main_commit(root: &Path) -> String {
        let output = Command::new("git").args(["rev-parse", "main"]).current_dir(root).output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    #[test]
    fn zit_open_own_view_with_root_graph_answers_as_open_own_layer() {
        let flat = repo("own-view-flat");
        let unbuilt = layered_repo("own-view-unbuilt");
        let state = temp_dir("own-view-answers-state");
        let no_index = format!("no index at {}", index_dir_in(&unbuilt, None).display());
        let mut failed = Vec::new();
        for (name, root, want) in [("flat folder", &flat, "none"), ("no registry", &unbuilt, no_index.as_str())] {
            let got = answer(open_own_view_with_root_graph(&state, root, None));
            let layer = answer(open_own_layer(&state, root, None));
            if got != want || layer != want {
                failed.push(format!("{name}: want {want}, got {got}, open_own_layer {layer}"));
            }
        }
        assert!(failed.is_empty(), "{failed:?}");
    }

    #[test]
    fn zit_a_stacked_folder_gets_its_pinned_chain_root_graph() {
        let root = layered_repo("own-view-root-graph");
        write(&root, "src/mid.rs", "pub fn midmarker() {}\n");
        for args in [
            &["add", "-A"][..],
            &["commit", "-q", "-m", "mid"],
            &["checkout", "-q", "-b", "leaf"],
            &["config", "branch.leaf.ccvcslibparent", "child"],
        ] {
            git(&root, args);
        }
        write(&root, "src/ownonly.rs", "pub fn ownonlymarker() {}\n");
        let (service, recorded) = service("own-view-root-graph");
        ensure_root(&service.shared, &root.to_string_lossy(), None);
        let ended = |line: &String| line.contains(" job end open ") || line.contains(" failed: ");
        recorded.jobs.wait_until(|lines| lines.iter().any(ended));
        let jobs = recorded.jobs.all();
        assert!(jobs.iter().find(|line| ended(line)).unwrap().ends_with(" ok"), "{jobs:?}");

        let state = &recorded.options.state_dir;
        let registry = Registry::open(state).unwrap().read().unwrap();
        let commit = main_commit(&root);
        let main_graphs: Vec<_> = registry
            .graphs
            .iter()
            .filter(|graph| graph.commit == commit && graph.state == StoreState::Published)
            .map(|graph| graph.identity.clone().unwrap())
            .collect();
        assert_eq!(registry.own_layers.len(), 1);
        let layer = &registry.own_layers[0];
        let own = layer.generations.iter().find(|own| Some(own.generation) == layer.current_generation).unwrap();
        assert_eq!((&own.state, own.pins.len()), (&StoreState::Published, 2));
        let identity = own.pins.last().unwrap().clone();
        assert_eq!(main_graphs, [identity.clone()]);

        let opened = open_own_view_with_root_graph(state, &root, None).unwrap().unwrap();
        assert_eq!(opened.root_graph_file, graph_file_path(state, &identity));
        assert_ne!(opened.root_graph_file, own.file);
        assert_eq!(
            opened.root_graph.layer_stamps().unwrap()[0].1.origin,
            Some(LayerOrigin::Graph { branch: "main".into(), identity })
        );
        for (name, in_root_graph) in [("a", true), ("midmarker", false), ("ownonlymarker", false)] {
            assert_eq!(!opened.root_graph.nodes_by_name(name).unwrap().is_empty(), in_root_graph, "root graph: {name}");
            assert!(!opened.view.nodes_by_name(name).unwrap().is_empty(), "view: {name}");
        }
    }
}
