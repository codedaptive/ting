// codechi:test zut
use super::resolve_parse_budget_ms;

#[test]
fn scales_with_size_up_to_the_cap() {
    let rows: [((u32, usize), u32); 8] = [
        ((10000, 0), 10000),
        ((10000, 99_999), 10000),
        ((10000, 100_000), 20000),
        ((10000, 1_000_000), 20000),
        ((30000, 500_000), 30000),
        ((0, 16), 0),
        ((5000, 250_000), 20000),
        ((0, 100_000), 10000),
    ];
    for ((base_ms, length), expected) in rows {
        assert_eq!(resolve_parse_budget_ms(base_ms, length), expected, "base {base_ms}, length {length}");
    }
}
