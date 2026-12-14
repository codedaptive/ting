# extract-base-walker

## cancellation
- Cancellation stops visits before or during the walk → tests/cancellation.rs::cancellation_stops_visits_before_or_during_the_walk
- Cancellation during value ref flush returns cancelled → tests/cancellation.rs::zut_cancellation_during_value_ref_flush_returns_cancelled
- Wrapper discards partial results and reports cancellation → tests/cancellation.rs::wrapper_discards_partial_results_and_reports_cancellation

## cpp
- Recovered declarations follow class and namespace braces → tests/cpp.rs::recovered_declarations_follow_class_and_namespace_braces

## function ids
- Same name functions on different lines get different ids → tests/function_ids.rs::same_name_functions_on_different_lines_get_different_ids

## hooks
- Consumed subtrees capture forward callbacks and skip initializers the hook already walked → tests/imports/hooks.rs::consumed_subtrees_capture_forward_callbacks_and_skip_initializers_the_hook_already_walked
- A handled call still visits the arguments → tests/imports/hooks.rs::a_handled_call_still_visits_the_arguments

## imports
- Reexports consult the source hook once and never count as declarations → tests/imports.rs::reexports_consult_the_source_hook_once_and_never_count_as_declarations

## members
- Missing php property name does not swallow its sibling → tests/members.rs::missing_php_property_name_does_not_swallow_its_sibling
- Target typed new belongs to its property → tests/members.rs::target_typed_new_belongs_to_its_property

## parse budget
- A parse past its budget returns the timeout answer → tests/parse_budget.rs::zit_a_parse_past_its_budget_returns_the_timeout_answer

## pascal
- Pascal qualified implementation calls belong to matching method not namesake → tests/pascal.rs::pascal_qualified_implementation_calls_belong_to_matching_method_not_namesake
- Pascal name reads respect routine and with scopes → tests/pascal.rs::pascal_name_reads_respect_routine_and_with_scopes
- A broken body recovers the class from its header and releases it at the next routine → tests/pascal.rs::a_broken_body_recovers_the_class_from_its_header_and_releases_it_at_the_next_routine
