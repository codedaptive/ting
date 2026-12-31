// codechi:test zut
use super::*;

#[test]
fn each_class_is_summed_on_its_own() {
    let rows = [((0, 0), (0, 0), (0, 0)), ((2, 0), (1, 0), (3, 0)), ((0, 4), (0, 3), (0, 7)), ((2, 5), (1, 3), (3, 8))];
    for ((a_code, a_data), (b_code, b_data), (code, data)) in rows {
        let sum = NotIndexedCounts { code: a_code, data: a_data } + NotIndexedCounts { code: b_code, data: b_data };
        assert_eq!(sum, NotIndexedCounts { code, data }, "({a_code}, {a_data}) + ({b_code}, {b_data})");
    }
}
