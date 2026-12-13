# Conditions

- infer_local_receiver_type returns nothing for unreadable source: tests/reading.rs::nearest_local_preserves_the_spelling_and_line
- infer_local_receiver_type ignores later declarations: tests/reading.rs::nearest_local_preserves_the_spelling_and_line
- infer_local_receiver_reading preserves raw and normalized types with the nearest line: tests/reading.rs::nearest_local_preserves_the_spelling_and_line
- infer_local_receiver_evidence retains the one-based line: tests/reading.rs::nearest_local_preserves_the_spelling_and_line
- js_written_receiver_type preserves a namespace qualifier: tests/reading.rs::nearest_local_preserves_the_spelling_and_line
- js_written_receiver_type rejects a different normalized name: tests/reading.rs::nearest_local_preserves_the_spelling_and_line
- typed_receiver_call keeps an untyped receiver open: tests/reading.rs::nearest_local_preserves_the_spelling_and_line
- typed_receiver_call refuses an undeclared capitalized type: tests/reading.rs::nearest_local_preserves_the_spelling_and_line
