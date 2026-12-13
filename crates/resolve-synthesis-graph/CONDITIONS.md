# resolve-synthesis-graph

- StoreSynthesisGraph::new and the staged view expose the same node by id, kind and exact name → tests/graph.rs::graph_and_stage_share_reads
- Case mismatches and missing ids yield no node → tests/graph.rs::graph_and_stage_share_reads
- Incoming and outgoing reads agree and respect kind filters → tests/graph.rs::graph_and_stage_share_reads
- File languages come from records → tests/graph.rs::graph_and_stage_share_reads
- Parked references match source and kind and reject empty ids → tests/graph.rs::graph_and_stage_share_reads
- An existing edge suppresses a staged duplicate → tests/graph.rs::graph_and_stage_share_reads
- Stored derived edges are hidden until staged again → tests/graph.rs::graph_and_stage_share_reads
- Successful reads leave no error → tests/graph.rs::graph_and_stage_share_reads
- enclosing_fn includes both ends and favors the last start-line tie → tests/graph.rs::source_positions_and_mock_directories_have_exact_boundaries
- An outside line has no enclosing function → tests/graph.rs::source_positions_and_mock_directories_have_exact_boundaries
- make_line_at counts newlines strictly before the byte index even on reversed lookups → tests/graph.rs::source_positions_and_mock_directories_have_exact_boundaries
- is_manual_mock_path accepts a mixed-case directory with backslashes → tests/graph.rs::source_positions_and_mock_directories_have_exact_boundaries
- A terminal name or partial directory match is rejected → tests/graph.rs::source_positions_and_mock_directories_have_exact_boundaries
- is_manual_mock_hidden_from hides mocks in production → tests/is_manual_mock_hidden_from.rs::production_cannot_resolve_a_mock_but_test_code_can
- Tests and other mocks may see them → tests/is_manual_mock_hidden_from.rs::production_cannot_resolve_a_mock_but_test_code_can
