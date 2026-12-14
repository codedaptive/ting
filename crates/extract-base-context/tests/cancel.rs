use extract_base_context::ExtractCancel;

#[test]
fn cancellation_is_visible_across_threads_and_only_to_clones() {
    let original = ExtractCancel::new();
    let worker = original.clone();
    assert!(!worker.is_set());
    std::thread::spawn(move || worker.set()).join().unwrap();
    assert!(original.is_set());
    assert!(!ExtractCancel::new().is_set());
}
