# Conditions

- Memo::get misses before insertion: tests/memo.rs::clear_discards_cached_answers_and_visibility_marks
- Memo::get returns the stored value: tests/memo.rs::put_returns_the_value_and_a_second_put_replaces_it
- Memo::put returns its input and replaces the previous answer: tests/memo.rs::put_returns_the_value_and_a_second_put_replaces_it
- Memo::get treats a poisoned lock as a miss: tests/memo.rs::a_poisoned_cache_remains_a_miss
- Memo::put skips a poisoned lock: tests/memo.rs::a_poisoned_cache_remains_a_miss
- RustMemo::clear discards cached chains and both kinds of visibility mark: tests/memo.rs::clear_discards_cached_answers_and_visibility_marks
- RustMemo::clear permits an empty cache: tests/memo.rs::clear_discards_cached_answers_and_visibility_marks
