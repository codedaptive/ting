# Conditions

- Brackets::first_from includes exact offsets and returns the length past the last bracket: tests/boundaries.rs::group_positions
- Brackets::index_at rejects gaps and accepts exact positions: tests/boundaries.rs::group_positions
- Brackets::innermost returns the last opener or the closed group's parent: tests/boundaries.rs::group_positions
- block_end handles a paired group and an unterminated group: tests/boundaries.rs::group_positions
- enclosing_block points only at statements, excluding type bodies and arguments: tests/boundaries.rs::group_positions
- is_type_body recognizes modified class headers and rejects ordinary statements: tests/boundaries.rs::group_positions
- end_of_statement skips nested commas and distinguishes expressions from statements: tests/boundaries.rs::expression_boundaries
- end_of_statement and end_of_constructor stop at EOF on unfinished groups: tests/boundaries.rs::expression_boundaries
- end_of_constructor distinguishes map initializers from constructor bodies: tests/boundaries.rs::expression_boundaries
- is_constructor_head accepts named constructors and excludes keywords and conditional calls: tests/boundaries.rs::expression_boundaries
- split_parameters flattens optional groups and ignores blank slots: tests/boundaries.rs::arguments
- split_parameters keeps nested commas and tolerates a missing closing bracket: tests/boundaries.rs::arguments
