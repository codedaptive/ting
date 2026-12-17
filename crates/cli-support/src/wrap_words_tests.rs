// codechi:test zut
use crate::wrap_words::wrap_words;

#[test]
fn zut_wrap_words() {
    let rows: [(&str, &str, usize, &[&str]); 4] = [
        ("fits exactly at width", "abcd efghi", 10, &["abcd efghi"]),
        ("breaks one word over", "abcd efghij", 10, &["abcd", "efghij"]),
        ("long word alone", "ab abcdefghijkl cd", 10, &["ab", "abcdefghijkl", "cd"]),
        ("single word", "word", 10, &["word"]),
    ];
    for (case, text, width, want) in rows {
        assert_eq!(wrap_words(text, width), want, "{case}");
    }
}
