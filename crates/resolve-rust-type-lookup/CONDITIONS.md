# Conditions

- rust_is_std_type recognizes primitives and standard containers: tests/types.rs::outside_types_are_distinct_from_missing_project_types
- rust_is_std_type rejects an unknown type: tests/types.rs::outside_types_are_distinct_from_missing_project_types
- rust_type_lookup distinguishes an outside name from a missing project name: tests/types.rs::outside_types_are_distinct_from_missing_project_types
- rust_std_methods separates inherent and wrapper methods: tests/types.rs::outside_types_are_distinct_from_missing_project_types
- rust_std_methods rejects unknown owners: tests/types.rs::outside_types_are_distinct_from_missing_project_types
- rust_type_text_at preserves nested commas and accepts empty text: tests/types.rs::outside_types_are_distinct_from_missing_project_types
