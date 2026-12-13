# Conditions

- Omitted languages are universal but an empty list is not: tests/applicable_frameworks.rs::omitted_languages_are_universal_but_an_empty_list_is_not
- Extraction uses languages not resolve languages and keeps reference identity order: tests/extract_frameworks.rs::extraction_uses_languages_not_resolve_languages_and_keeps_reference_identity_order
- Extract frameworks preserves contributions after string panic: tests/extract_frameworks.rs::extract_frameworks_preserves_contributions_after_string_panic
- Extract frameworks preserves contributions after owned string panic: tests/extract_frameworks.rs::extract_frameworks_preserves_contributions_after_owned_string_panic
- Extract frameworks preserves contributions after non string panic: tests/extract_frameworks.rs::extract_frameworks_preserves_contributions_after_non_string_panic
- Failed detection is isolated without reordering successes: tests/framework_registry_detect.rs::failed_detection_is_isolated_without_reordering_successes
- Get is exact and unknown names have no resolver: tests/framework_registry_get.rs::get_is_exact_and_unknown_names_have_no_resolver
- Register replaces a resolver of the same name by removing it then appending: tests/framework_registry_register.rs::register_replaces_a_resolver_of_the_same_name_by_removing_it_then_appending
- Resolve languages precedes languages including an empty override: tests/resolving_frameworks.rs::resolve_languages_precedes_languages_including_an_empty_override
