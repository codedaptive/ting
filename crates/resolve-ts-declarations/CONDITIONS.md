# Conditions

- is_ts_class_member checks both the owner and line range: tests/boundaries.rs::class_heads
- ts_head_supertypes drops generic constraints and keeps qualified names in order: tests/boundaries.rs::class_heads
- ts_head_supertypes distinguishes missing text from an unsupported base expression: tests/boundaries.rs::class_heads
- ts_imported_node leaves unbound names open and distinguishes an unresolved external import: tests/boundaries.rs::field_at_limit
- ts_field_line_through_bases reads a direct declaration even at the depth limit: tests/boundaries.rs::field_at_limit
- ts_field_line_through_bases stops at the limit on a missing field and refuses a recursive read: tests/boundaries.rs::field_at_limit
