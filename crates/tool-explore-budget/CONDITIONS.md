# tool-explore-budget

- Cliffs free slots before the ranked max files limit → tests/cases/allocate_explore_budget.rs::cliffs_free_slots_before_the_ranked_max_files_limit
- Named files are not limited by the ordinary seventy percent valve → tests/cases/allocate_explore_budget.rs::named_files_are_not_limited_by_the_ordinary_seventy_percent_valve
- Pinned zero evidence is admitted and retains input order → tests/cases/allocate_explore_budget.rs::pinned_zero_evidence_is_admitted_and_retains_input_order
- Spending and pending file reservations bound the current file → tests/cases/file_render_budget.rs::spending_and_pending_file_reservations_bound_the_current_file
- Exact fit does not trim or evaluate overhead → tests/cases/overrun_header_limit.rs::exact_fit_does_not_trim_or_evaluate_overhead
- One unit over budget returns overhead less fixed costs → tests/cases/overrun_header_limit.rs::one_unit_over_budget_returns_overhead_less_fixed_costs
- Insufficient overhead saturates header limit at zero → tests/cases/overrun_header_limit.rs::insufficient_overhead_saturates_header_limit_at_zero
- Generous budget needs no header limit → tests/cases/overrun_header_limit.rs::generous_budget_needs_no_header_limit
- Ascii header and body include all section costs → tests/cases/section_cost.rs::ascii_header_and_body_include_all_section_costs
- Non ascii body is counted in utf16 units not bytes → tests/cases/section_cost.rs::non_ascii_body_is_counted_in_utf16_units_not_bytes
- Empty body still includes language and fence cost → tests/cases/section_cost.rs::empty_body_still_includes_language_and_fence_cost
- With no later reservations, the whole remaining envelope after the header is funded → tests/cases/file_render_budget.rs::spending_and_pending_file_reservations_bound_the_current_file
- A partial reservation counts only if its header and minimum slice fit → tests/cases/file_render_budget.rs::minimum_payable_slice
- An exhausted envelope saturates remaining space at zero → tests/cases/file_render_budget.rs::minimum_payable_slice
- Pinned and named files may spend spare room above the ordinary ceiling → tests/cases/file_render_budget.rs::named_and_pinned_can_spend_spare_room
- An empty group pays the file header and fence without a language tag → tests/cases/file_render_budget.rs::spending_and_pending_file_reservations_bound_the_current_file
- Header names are deduplicated before applying the symbol cap, including zero → tests/cases/file_render_budget.rs::distinct_header_names_are_capped
