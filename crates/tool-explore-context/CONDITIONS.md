# tool-explore-context

- Only paths connecting two query roots render and dynamic hops are marked → tests/cases/build_call_paths_section.rs::only_paths_connecting_two_query_roots_render_and_dynamic_hops_are_marked
- Weak matches name distinct directories and warn about incomplete results → tests/cases/build_low_confidence_note.rs::note_is_honest_and_deduplicates_directories
- Context assembly retains entry points, call paths, counts and code → tests/cases/build_task_context.rs::assemble_and_format_without_a_store_or_disk_substitute
- Source errors propagate and code can be disabled or bounded → tests/cases/build_task_context.rs::source_errors_propagate_and_code_can_be_disabled_or_bounded
- Empty context still has structured arrays → tests/cases/format_context_as_json.rs::empty_context_still_has_structured_arrays
- Populated node fields keep their exact JSON order and spelling → tests/cases/format_context_as_json.rs::nav_rework_populated_node_projection_matches_pinned_json_text
- Generated entries sort last and related generated symbols disappear → tests/cases/format_context_as_markdown.rs::generated_entries_sort_last_and_related_generated_symbols_disappear
- Byte sizes use KB from 1024 and MB from 1048576, with one decimal place → tests/contracts.rs::byte_units_switch_at_binary_thresholds
- Context defaults limit code blocks and source size → tests/contracts.rs::context_defaults_limit_code_blocks_and_source_size
