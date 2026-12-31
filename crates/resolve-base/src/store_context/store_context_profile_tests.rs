//! `StoreContext::profile`: no unit tests here. Its tests built a `StoreContext` over a real store, which is a repo
//! integration test's job (a fresh context's profile is empty). The counted calls are covered by
//! crates/ccting/tests/resolve/store_context_profile.rs `rit_each_call_counts_the_method_and_its_reads`. The file
//! stays without tests because files are not deleted.
