// codechi:test zut
use super::join_relative::join_relative;

// Fork terraform.ts:250-258, with the port's root spelled "".
#[test]
fn zut_join_relative_normalizes_to_the_stored_shape() {
    let rows = [
        ("examples/complete", "../../", ""),
        ("examples/complete", "../../modules/vpc-endpoints", "modules/vpc-endpoints"),
        ("", "./modules/vpc", "modules/vpc"),
        ("", "./", ""),
        ("a/b", "./c/../d/", "a/b/d"),
        ("", "../shared", "../shared"),
    ];
    for (base, rel, expected) in rows {
        assert_eq!(join_relative(base, rel), expected, "join_relative({base:?}, {rel:?})");
    }
}
