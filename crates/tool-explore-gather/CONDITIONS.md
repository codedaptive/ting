# tool-explore-gather

- Type only references are not execution neighbors → tests/cases/entry_connection_ids.rs::type_only_references_are_not_execution_neighbors
- An empty gather does not turn a graph failure into no results → tests/cases/gather_errors.rs::an_empty_gather_does_not_turn_a_graph_failure_into_no_results
- A path on disk is pinned when there is no focus → tests/cases/gather_explore.rs::a_path_on_disk_is_pinned_when_there_is_no_focus
- A pinned path outside the focus is dropped and flagged → tests/cases/gather_explore.rs::a_pinned_path_outside_the_focus_is_dropped_and_flagged
- A path missing from disk is never pinned → tests/cases/gather_explore.rs::a_path_missing_from_disk_is_never_pinned
- A named symbol seeds the subgraph → tests/cases/gather_explore.rs::a_named_symbol_seeds_the_subgraph
- Only c family type references are member edges → tests/cases/is_c_member_type_edge.rs::only_c_family_type_references_are_member_edges
- is_interface_owned_member rejects a method without an incoming containment edge → tests/project_handle.rs::method_without_an_owner_is_not_an_interface_member
- Only interface containment marks a method as a signature → tests/project_handle.rs::only_interface_containment_marks_a_method_as_a_signature
- Query tokens strip extensions, skip short or invalid words and stop at 16 distinct names → tests/project_handle.rs::tokens_keep_first_occurrences_and_stop_at_sixteen
- An in-tree directory stays in the query without a pin → tests/cases/gather_explore.rs::directory_inside_root_is_a_miss
- An outside directory is a miss by parent path, absolute path or link → tests/cases/gather_explore.rs::directory_outside_root_is_a_miss
- A symlink loop fails the probe instead of becoming a missing path → tests/cases/gather_explore.rs::symlink_loops_are_not_reported_as_missing_files
- A NUL byte fails the probe even though directories also return InvalidInput → tests/cases/gather_explore.rs::nul_is_a_path_error
