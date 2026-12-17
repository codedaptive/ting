// codechi:test zut
//! `split_parameters` (4fdda779, override-parameters.ts:340-351).

use super::split_parameters::split_parameters;

#[test]
fn split_parameters_splits_at_top_level_commas() {
    let rows: [(&str, &[&str]); 6] = [
        ("", &[]),
        ("string key", &["string key"]),
        (
            " List<string> keys ,double count",
            &["List<string> keys", "double count"],
        ),
        (
            "Dictionary<string, int> map, Func<int, bool> f",
            &["Dictionary<string, int> map", "Func<int, bool> f"],
        ),
        (
            "@Named(\"a, b\") String id, int n",
            &["@Named(\"a, b\") String id", "int n"],
        ),
        ("a, , b,", &["a", "b"]),
    ];
    for (list, expected) in rows {
        assert_eq!(split_parameters(list), expected, "{list}");
    }
}
