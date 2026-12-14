# Conditions

- A slash prefixed suffix selects a file not a variable: tests/match_by_file_path.rs::a_slash_prefixed_suffix_selects_a_file_not_a_variable
- Multiple basename matches without a suffix are ambiguous: tests/match_by_file_path.rs::multiple_basename_matches_without_a_suffix_are_ambiguous
- A single basename without a suffix has lower confidence: tests/match_by_file_path.rs::a_single_basename_without_a_suffix_has_lower_confidence
- An exact file path beats an earlier suffix: tests/match_by_file_path.rs::an_exact_file_path_beats_an_earlier_suffix
- The closer suffix wins: tests/match_by_file_path.rs::the_closer_suffix_wins
- The same language family breaks equal proximity: tests/match_by_file_path.rs::the_same_language_family_breaks_equal_proximity
- A matching non file alone does not resolve: tests/match_by_file_path.rs::a_matching_non_file_alone_does_not_resolve
- An exact qualified name gets point ninety five: tests/match_by_qualified_name.rs::an_exact_qualified_name_gets_point_ninety_five
- Among several exact hits the call sites file wins: tests/match_by_qualified_name.rs::among_several_exact_hits_the_call_sites_file_wins
- A partial match needs a scope boundary: tests/match_by_qualified_name.rs::a_partial_match_needs_a_scope_boundary
- A partial match prefers the ref languages family then the call site file: tests/match_by_qualified_name.rs::a_partial_match_prefers_the_ref_languages_family_then_the_call_site_file
- A csharp using names a namespace or its own statement: tests/match_by_qualified_name.rs::a_csharp_using_names_a_namespace_or_its_own_statement
- A method of the named class resolves: tests/match_class_method.rs::a_method_of_the_named_class_resolves
- Another class s method of the same name does not match: tests/match_class_method.rs::another_class_s_method_of_the_same_name_does_not_match
- A method in another language family is skipped: tests/match_class_method.rs::a_method_in_another_language_family_is_skipped
- The registered resolver satisfies the shared language contract: tests/language.rs::language_contract
- CFQuery and COBOL use class lookup and allow fuzzy matching → tests/language.rs::fuzzy_names_contract
