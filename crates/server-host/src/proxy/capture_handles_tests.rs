use super::capture_handles::capture_handles;

#[test]
fn capture_handles_keeps_distinct_valid_handles() {
    let rows = [
        ("all distinct", [30, 10, 20], vec![10, 20, 30]),
        ("null", [0, 20, 30], vec![20, 30]),
        ("invalid", [10, -1, 30], vec![10, 30]),
        ("both invalid values", [0, -1, 30], vec![30]),
        ("only invalid values", [0, -1, 0], vec![]),
        ("adjacent duplicate", [10, 10, 30], vec![10, 30]),
        ("separated duplicate", [10, 20, 10], vec![10, 20]),
        ("all duplicate", [10, 10, 10], vec![10]),
    ];
    for (name, handles, expected) in rows {
        let mut actual = capture_handles(handles);
        actual.sort_unstable();
        assert_eq!(actual, expected, "{name}");
    }
}
