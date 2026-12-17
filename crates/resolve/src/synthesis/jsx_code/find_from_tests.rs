// codechi:test zut
use super::find_from::find_from;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

#[test]
fn finds_the_next_occurrence_at_or_after_from() {
    // 4fdda779 jsx-code.ts:263: `src.indexOf('*/', i + 2)`.
    let src = chars("a*/b*/");
    assert_eq!(find_from(&src, "*/", 0), Some(1));
    assert_eq!(find_from(&src, "*/", 1), Some(1));
    assert_eq!(find_from(&src, "*/", 2), Some(4));
}

#[test]
fn none_where_index_of_gives_minus_one() {
    // 4fdda779 jsx-code.ts:264: -1 when the needle is not found from `from` on.
    assert_eq!(find_from(&chars("a*/b*/"), "*/", 5), None);
    assert_eq!(find_from(&chars("ab"), "*/", 0), None);
    assert_eq!(find_from(&chars(""), "\"", 0), None);
    assert_eq!(find_from(&chars("ab"), "b", 9), None);
}
