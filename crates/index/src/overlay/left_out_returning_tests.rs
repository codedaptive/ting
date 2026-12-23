// codechi:test zut
use super::left_out_returning::left_out_returning;

#[test]
fn left_out_returning_reads_the_parent_diff_once_only_for_own_rows() {
    for (missing, changed, expected, calls) in [
        ("z b a inherited", Some("b"), vec!["a", "z"], 1),
        ("a", Some(""), vec!["a"], 1),
        ("a", None, vec![], 1),
        ("inherited", Some(""), vec![], 0),
    ] {
        let paths = |s: &str| s.split_whitespace().map(String::from).collect();
        let mut reads = 0;
        let result = left_out_returning(&paths(missing), &mut |p| Ok(p != "inherited"), &mut || {
            reads += 1;
            changed.map(paths)
        });
        assert_eq!(result.unwrap(), expected, "{missing} {changed:?}");
        assert_eq!(reads, calls, "{missing} {changed:?}");
    }
}
