# Conditions

- The registered resolver satisfies the shared language contract: tests/language.rs::language_contract
- go_type_position_target preserves a missing target: tests/match_go_chained_call.rs::go_member_references_use_a_unique_matching_owner
- go_member_function_ref recognizes a unique matching owner at 0.8: tests/match_go_chained_call.rs::go_member_references_use_a_unique_matching_owner
- go_member_function_ref refuses an unrelated owner and ambiguous methods: tests/match_go_chained_call.rs::go_member_references_use_a_unique_matching_owner
- match_go_asserted_call selects u_get at 0.9 for an asserted project type's method, over its namesake: tests/match_go_asserted_call.rs::resolves_go_asserted_call
- match_go_asserted_call refuses a project target for an asserted outside type: tests/match_go_asserted_call.rs::resolves_go_asserted_call
- match_go_asserted_call leaves the call open for no assertion on the line: tests/match_go_asserted_call.rs::resolves_go_asserted_call
- match_go_asserted_call selects t_get at 0.9 for two links of the name after assertions: the first's type: tests/match_go_asserted_call.rs::resolves_go_asserted_call
- match_go_chained_call selects route_get at 0.9 for a later fluent link, on the type the link before returns: tests/match_go_chained_call.rs::resolves_go_chained_call
- match_go_chained_call refuses a project target for a call's result of an outside type: tests/match_go_chained_call.rs::resolves_go_chained_call
- match_go_chained_call leaves the call open for a call written at its own name: tests/match_go_chained_call.rs::resolves_go_chained_call
- match_go_chained_call refuses a project target for a receiver that can't be typed: tests/match_go_chained_call.rs::resolves_go_chained_call
- match_go_indexed_call selects store_exec at 0.9 for the element type's method, over its namesake: tests/match_go_indexed_call.rs::resolves_go_indexed_call
- match_go_indexed_call leaves the call open for no `].` on the line: tests/match_go_indexed_call.rs::resolves_go_indexed_call
- match_go_indexed_call leaves the call open for a call written at its own name: tests/match_go_indexed_call.rs::resolves_go_indexed_call
- match_go_indexed_call leaves the call open for a receiver that can't be typed: tests/match_go_indexed_call.rs::resolves_go_indexed_call
