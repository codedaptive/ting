// codechi:test zut
use std::collections::HashMap;

use super::go_type_param_list;

#[test]
fn each_name_takes_the_next_constraint_written() {
    // Fork name-matcher.ts:27756-27774.
    let rows: [(&str, &[(&str, &str)]); 6] = [
        ("T any", &[("T", "any")]),
        ("K comparable, V Validator", &[("K", "comparable"), ("V", "Validator")]),
        ("A, B Number", &[("A", "Number"), ("B", "Number")]),
        ("T", &[("T", "")]),
        ("S ~[]E, E any", &[("S", "~[]E"), ("E", "any")]),
        ("P Pair[K, V]", &[("P", "Pair[K, V]")]),
    ];
    for (inner, want) in rows {
        let want: HashMap<String, String> = want.iter().map(|(n, c)| (n.to_string(), c.to_string())).collect();
        assert_eq!(go_type_param_list(inner), want, "{inner:?}");
    }
}
