// codechi:test zut
use super::name_list::name_list;

#[test]
fn name_list_shows_up_to_five_names_and_counts_the_rest() {
    let rows: [(&[&str], &str); 4] = [
        (&[], ""),
        (&["a"], "a"),
        (&["a", "b", "c", "d", "e"], "a, b, c, d, e"),
        (&["a", "b", "c", "d", "e", "f", "g"], "a, b, c, d, e, +2 more"),
    ];
    for (names, expected) in rows {
        assert_eq!(name_list(names), expected, "{names:?}");
    }
}
