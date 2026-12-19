use super::join_workers::join_workers;
#[test]
fn joins_all_panics_preserving_the_first_owned_message() {
    let err = std::thread::scope(|scope| {
        join_workers(vec![
            scope.spawn(|| std::panic::panic_any(String::from("owned"))),
            scope.spawn(|| panic!("second")),
        ])
    })
    .unwrap_err();
    assert_eq!(err.reason, "owned");
}
