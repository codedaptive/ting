// codechi:test zit
use super::fake_reads_tests::Reads;
use super::orphans_store_over;

#[test]
fn borrows_the_callers_reads_without_reading() {
    let reads = Reads::default();
    let store = orphans_store_over(&reads);
    assert!(std::ptr::eq(store.reads, &reads));
    assert_eq!(reads.calls.get(), 0);
}
