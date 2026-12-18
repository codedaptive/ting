// codechi:test zit
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn zit_resident_memory_tracks_touched_pages_in_bytes() {
    use super::resident_memory_bytes::resident_memory_bytes;

    let before = resident_memory_bytes();
    assert!(before > 0);
    let mut allocation = vec![0_u8; 64 * 1024 * 1024];
    for byte in allocation.iter_mut().step_by(4096) {
        *byte = 1;
    }
    std::hint::black_box(&allocation);
    let after = resident_memory_bytes();
    drop(allocation);
    assert!(after >= before + 50 * 1024 * 1024, "before: {before}, after: {after}");
}
