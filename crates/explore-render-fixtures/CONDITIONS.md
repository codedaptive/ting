# Render inputs

The tests that consume these inputs check rendering behavior.

- gather supplies an unpinned query for focus filtering → ../tool-explore-summary/tests/cases/build_explore_empty_answer.rs::a_result_dropped_by_focus_answers_with_the_focus_text_and_no_source
- group carries the supplied nodes into section selection → ../tool-explore-adaptive/tests/cases/adaptive_signature_offsets.rs::name_lines_at_offsets_two_and_three_are_selected_trimmed_and_not_proven
- context lends the supplied project and evidence to the renderer → ../tool-explore-parts/tests/cases/body_focus_lines.rs::call_sites_into_other_named_symbols_are_body_focus_not_self_calls
- budget funds the section where a covered body is omitted → ../tool-explore-clusters/tests/cases/delivery.rs::a_covered_body_becomes_a_reference_and_a_short_span_stays_verbatim
