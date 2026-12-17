// codechi:test zut
use super::push_header_lines::push_header_lines;

#[test]
fn each_field_is_appended_as_one_crlf_line_in_order() {
    let fields = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect()
    };
    for (headers, expected) in [
        (fields(&[]), "HEAD\r\n"),
        (fields(&[("Host", "127.0.0.1:7")]), "HEAD\r\nHost: 127.0.0.1:7\r\n"),
        (fields(&[("B", "2"), ("a", "1")]), "HEAD\r\nB: 2\r\na: 1\r\n"),
    ] {
        let mut head = "HEAD\r\n".to_string();
        push_header_lines(&mut head, &headers);
        assert_eq!(head, expected, "{headers:?}");
    }
}
