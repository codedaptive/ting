//! `StoreContext::memoized`: no unit tests here. Its tests built a `StoreContext` over a real store, which is a repo
//! integration test's job (a failed store read answers empty, is kept for `take_error`, and is read again on the
//! next call). The memo-hit and memos-off integration tests in crates/ccting/tests/resolve/store_context_resolution.rs
//! cover it; the failed-load case is not tested here. The file stays without tests because files are not deleted.
