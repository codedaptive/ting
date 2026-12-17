// codechi:test rit
use super::open_writer_handles::open_writer_handles;
use ::shared::test_support::TempDir;

#[test]
fn opening_creates_the_sidecar_and_no_delta_file() {
    let dir = TempDir::new("writer-handles-open");
    let sidecar = dir.join("ccting-search.db");
    let _handles = open_writer_handles(&sidecar).unwrap();
    assert!(sidecar.is_file());
    assert!(!dir.join("ccting-search-delta.db").exists());
}
