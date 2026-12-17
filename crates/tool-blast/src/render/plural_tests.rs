// codechi:test zut
use super::plural::plural;

#[test]
fn one_is_singular_every_other_count_plural() {
    assert_eq!(plural(1, "area"), "1 area");
    assert_eq!(plural(0, "area"), "0 areas");
    assert_eq!(plural(2, "changed file"), "2 changed files");
}
