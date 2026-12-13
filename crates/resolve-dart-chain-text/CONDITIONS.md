# Conditions

- dart_group_close balances nested calls and stops after 8000 bytes: tests/boundaries.rs::group_limits
- dart_group_open skips complete groups, stops at a statement and limits the backward scan to 3999 bytes: tests/boundaries.rs::group_limits
- dart_type_arguments_end requires a valid follower and balanced angles within 400 bytes: tests/boundaries.rs::group_limits
- dart_simple_type_name removes qualifiers, nullability and arguments but refuses malformed names: tests/boundaries.rs::group_limits
- dart_name_start uses a start or end column before falling back to the first occurrence: tests/boundaries.rs::source_offset
- dart_name_start rejects nonexistent lines and missing spellings: tests/boundaries.rs::source_offset
- read_dart_chain keeps calls and index links in source order: tests/boundaries.rs::chain_order
- read_dart_chain declines cascades, malformed calls and chains beyond 32 steps: tests/boundaries.rs::chain_order
