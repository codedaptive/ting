// codechi:test zut
use super::ini_tables::ini_tables;

#[test]
fn split_ini_tables() {
    for (label, input, expected) in [
        ("no header", "key = [1]\n[[array]]", vec![]),
        (
            "headers and exact bodies",
            "preamble\n [ tool.'a'.\"b\" ] # note\nx = 1\n\t[next]\n[[nested]]\n",
            vec![("tool.a.b", "\nx = 1\n"), ("next", "\n[[nested]]\n")],
        ),
        ("empty final body", "[one]\r\n[two]", vec![("one", "\r\n"), ("two", "")]),
    ] {
        let tables = ini_tables(input);
        let actual: Vec<_> = tables.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert_eq!(actual, expected, "{label}");
    }
}
