# tool-explore-flow

- Real native grammar labels only unchanged indexed source and errors do not become unconditional → tests/cases/flow_branch_label.rs::real_native_grammar_labels_only_unchanged_indexed_source_and_errors_do_not_become_unconditional
- Flow edge marks prints the marks the edge carries → tests/cases/flow_edge_marks.rs::flow_edge_marks_prints_the_marks_the_edge_carries
- A single token names nothing → tests/cases/resolve_named_flow.rs::a_single_token_names_nothing
- Two named symbols chain through their call site → tests/cases/resolve_named_flow.rs::two_named_symbols_chain_through_their_call_site
- A focus that excludes the callee clears the chain and its sites → tests/cases/resolve_named_flow.rs::a_focus_that_excludes_the_callee_clears_the_chain_and_its_sites
- Without a call edge the names do not chain → tests/cases/resolve_named_flow.rs::without_a_call_edge_the_names_do_not_chain
- A single token propagates a pending graph error → tests/cases/resolve_named_flow.rs::single_token_propagates_pending_errors
