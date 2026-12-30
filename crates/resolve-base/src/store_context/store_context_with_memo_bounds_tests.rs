//! `StoreContext::with_memo_bounds`: no unit tests here. Its tests built a `StoreContext` over a real store, which is
//! a repo integration test's job. Their cases are covered by
//! crates/ccting/tests/resolve/store_context_resolution.rs `rit_with_the_memos_off_every_call_reads` and
//! `rit_a_second_call_is_a_memo_hit_and_reads_nothing`; the sizing is tested in context_memo_new_tests.rs and
//! memo_bounds_default_tests.rs. The file stays without tests because files are not deleted.
