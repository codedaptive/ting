use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_a_multi_language_repository_reads_back_through_the_store", move || {
        let tree = temp_tree("index-pipeline");
        let root = tree.root.join("repo");
        repository(&root);
        let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
        let options = IndexOptions {
            scan: Some(ScanConfig {
                overrides: HashMap::from([(".txt".to_string(), Language::Unknown)]),
                ..ScanConfig::default()
            }),
            threads: 3,
            indexed_at: Some(1_000),
            ..IndexOptions::default()
        };
        let never = AtomicBool::new(false);
        let result = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, Some(&never)).unwrap();

        assert!(result.success, "{result:?}");
        assert_eq!(result.files_discovered, 10);
        assert_eq!(
            (result.files_indexed, result.files_unsupported, result.files_errored),
            (9, 1, 0)
        );
        assert!(matches!(result.resolution, ResolutionOutcome::Ran(_)), "{:?}", result.resolution);
        let counts = store.counts().unwrap();
        assert_eq!(counts.files, 10);
        assert_eq!(
            (counts.nodes, counts.edges),
            (result.nodes_created, result.edges_created)
        );
        assert_eq!(counts.pending_references, 0, "resolved, or parked as failed");
        let greet = &store.nodes_by_name("greet").unwrap()[0];
        let helper = &store.nodes_by_name("helper").unwrap()[0];
        let calls = store.edges_out(&greet.id, &[EdgeKind::Calls]).unwrap();
        assert!(calls.iter().any(|e| e.target == helper.id), "the call across files: {calls:?}");

        let files = store.all_files().unwrap();
        let languages: Vec<(&str, Language)> = files.iter().map(|f| (f.path.as_str(), f.language)).collect();
        for expected in [
            ("src/greet.rs", Language::Rust),
            ("src/lib.rs", Language::Rust),
            ("Sources/App/Model.swift", Language::Swift),
            ("web/app.ts", Language::Typescript),
            ("config/settings.yaml", Language::Yaml),
            ("res/UserMapper.xml", Language::Xml),
            ("app/Index.ets", Language::Arkts),
            ("notes/todo.txt", Language::Unknown),
        ] {
            assert!(languages.contains(&expected), "{expected:?} in {languages:?}");
        }
        let record = |path: &str| store.file_by_path(path).unwrap().unwrap();
        let code = |path: &str| record(path).errors.unwrap()[0].code.clone();
        assert_eq!(code("notes/todo.txt").as_deref(), Some("no_extractor"));
        assert!(record("app/Index.ets").errors.is_none());
        assert_eq!(code("src/broken.rs").as_deref(), Some("parse_error"));
        // app/Index.ets gives 3 nodes: its file, the `Index` struct and its `build` method. Extract's golden
        // crates/extract-golden/tests/extract/golden/arkts/entry__src__ohosTest__ets__testability__pages__Index.ets.json
        // shows the same shapes.
        assert_eq!(
            (
                record("src/broken.rs").node_count,
                record("app/Index.ets").node_count,
                record("notes/todo.txt").node_count,
            ),
            (1, 3, 0)
        );
        assert!(files.iter().all(|f| f.indexed_at == 1_000));

        let render = store.nodes_by_name("render").unwrap();
        assert_eq!(render.len(), 1);
        assert_eq!(
            (render[0].kind, render[0].language),
            (NodeKind::Function, Language::Typescript)
        );
        assert_eq!(store.nodes_by_name("Model").unwrap()[0].language, Language::Swift);
        let index = store.nodes_by_name("Index").unwrap();
        assert_eq!(index.len(), 1);
        assert_eq!((index[0].kind, index[0].language), (NodeKind::Struct, Language::Arkts));
        let build = store.nodes_by_name("build").unwrap();
        assert_eq!(build.len(), 1);
        assert_eq!((build[0].kind, build[0].language), (NodeKind::Method, Language::Arkts));
        assert!(!store.nodes_by_file("res/UserMapper.xml").unwrap().is_empty());
        let into_render = store.edges_in(&render[0].id, &[EdgeKind::Contains]).unwrap();
        assert_eq!(into_render.len(), 1);
        let file_node = store.node_by_id(&into_render[0].source).unwrap().unwrap();
        assert_eq!(
            (file_node.kind, file_node.file_path.as_str()),
            (NodeKind::File, "web/app.ts")
        );
        let out_of_file = store.edges_out(&file_node.id, &[EdgeKind::Contains]).unwrap();
        assert!(out_of_file.iter().any(|e| e.target == render[0].id));
    });
}
