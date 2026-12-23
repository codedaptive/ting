// codechi:test zut
use super::absent_own_rows::absent_own_rows;

#[test]
fn absent_own_rows_skips_present_files_and_tombstones() {
    for (held, expected) in [
        ("z present a tombstone", vec!["a", "z"]),
        ("present tombstone", vec![]),
    ] {
        let result = absent_own_rows(
            &held.split_whitespace().map(String::from).collect(),
            &|p| p == "present",
            &mut |p| Ok(p != "tombstone"),
        );
        assert_eq!(result.unwrap(), expected, "{held}");
    }
}
