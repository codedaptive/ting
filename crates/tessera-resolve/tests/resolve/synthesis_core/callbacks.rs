use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    // The fork's QueryBuilder reads: getNodesByKind (file_path, start_line, id), getOutgoingEdges / getIncomingEdges
    // (kind, target or source, line, col), getNodeById, getNodesByName, and getDistinctFileLanguages (5541).
    ("rit_the_store_graph_reads_in_the_forks_order", || {
        let index = SynthIndex::new(
            &[
                ("src/App.swift", APP),
                (
                    "src/lib.rs",
                    "pub struct S;\nimpl S {\n    pub fn go(&self) {}\n}\n",
                ),
            ],
            false,
        );
        let graph = index.graph();
        let store = index.store();
        let functions = graph.nodes_of_kind(NodeKind::Function);
        assert_eq!(
            functions,
            store.nodes_by_kind(NodeKind::Function).expect("read")
        );
        let order: Vec<(String, u32, String)> = functions
            .iter()
            .map(|n| (n.file_path.clone(), n.start_line, n.id.clone()))
            .collect();
        let mut sorted = order.clone();
        sorted.sort();
        assert!(!order.is_empty());
        assert_eq!(order, sorted);

        let file = "file:src/App.swift";
        let prod = id_of(&graph, "prod");
        assert_eq!(
            graph.edges_out(file, &[EdgeKind::Contains]),
            store.edges_out(file, &[EdgeKind::Contains]).expect("read")
        );
        assert_eq!(graph.edges_out(file, &[EdgeKind::Contains]).len(), 2);
        assert_eq!(
            graph.edges_in(&prod, &[EdgeKind::Contains]),
            store.edges_in(&prod, &[EdgeKind::Contains]).expect("read")
        );
        assert!(graph.edges_out(file, &[EdgeKind::Calls]).is_empty());
        assert_eq!(
            graph.node_by_id(&prod),
            store.node_by_id(&prod).expect("read")
        );
        assert_eq!(graph.node_by_id("no-such-node"), None);
        assert_eq!(
            graph.nodes_by_name("go"),
            store.nodes_by_name("go").expect("read")
        );
        assert_eq!(
            graph.file_languages(),
            BTreeSet::from([Language::Rust, Language::Swift])
        );
        assert!(graph.errors.take().is_none());
    }),
    ("the_per_channel_cap_is_forty", || {
        // callback-synthesizer.ts:57.
        assert_eq!(MAX_CALLBACKS_PER_CHANNEL, 40);
    }),
    // synth-utils.ts:19-36 makeLineAt: `baseLine` plus the newlines strictly before `idx`.
    ("make_line_at_counts_the_newlines_before_an_index", || {
        let line_at = make_line_at("a\nbc\n\nd", 10);
        assert_eq!(line_at(0), 10);
        assert_eq!(line_at(1), 10);
        assert_eq!(line_at(2), 11);
        assert_eq!(line_at(5), 12);
        assert_eq!(line_at(6), 13);
        assert_eq!(line_at(100), 13);
    }),
    // synth-utils.ts:39-49 enclosingFn and FN_KINDS (:9: method, function, component): the latest-starting encloser
    // wins, `>=` so a later node with the same start replaces an earlier one.
    ("enclosing_fn_picks_the_latest_starting_function_kind", || {
        let nodes = [
            span(NodeKind::Class, "Owner", 1, 20),
            span(NodeKind::Method, "outer", 2, 10),
            span(NodeKind::Function, "inner", 4, 6),
            span(NodeKind::Component, "View", 12, 14),
            span(NodeKind::Variable, "value", 15, 15),
        ];
        assert_eq!(enclosing(&nodes, 5), Some("inner"));
        assert_eq!(enclosing(&nodes, 8), Some("outer"));
        assert_eq!(enclosing(&nodes, 13), Some("View"));
        assert_eq!(enclosing(&nodes, 15), None);
        assert_eq!(enclosing(&nodes, 25), None);

        let tied = [
            span(NodeKind::Method, "first", 3, 5),
            span(NodeKind::Method, "second", 3, 7),
        ];
        assert_eq!(enclosing(&tied, 4), Some("second"));
        let reversed = [tied[1].clone(), tied[0].clone()];
        assert_eq!(enclosing(&reversed, 4), Some("first"));
    }),
    // name-matcher.ts:2244-2246: a `__mocks__/` directory anywhere, after `\` -> `/` and lowercasing.
    ("a_manual_mock_path_is_a_file_under_mocks", || {
        assert!(is_manual_mock_path("src/__mocks__/api.ts"));
        assert!(is_manual_mock_path("__mocks__/api.ts"));
        assert!(is_manual_mock_path("src\\__MOCKS__\\Api.ts"));
        assert!(!is_manual_mock_path("src/mocks/api.ts"));
        assert!(!is_manual_mock_path("src/__mocks__"));
        assert!(!is_manual_mock_path("src/not__mocks__/api.ts"));
    }),
    // name-matcher.ts:2255-2257: hidden when the candidate is a manual mock and the referrer is not test code.
    ("a_manual_mock_is_hidden_only_from_production_code", || {
        assert!(is_manual_mock_hidden_from(
            "src/__mocks__/api.ts",
            "src/app.ts"
        ));
        assert!(!is_manual_mock_hidden_from(
            "src/__mocks__/api.ts",
            "src/app.test.ts"
        ));
        assert!(!is_manual_mock_hidden_from("src/api.ts", "src/app.ts"));
    }),
];
