// codechi:test zut
use super::ordinary_exit::ordinary_exit;

#[test]
fn only_the_idle_code_is_ordinary() {
    let rows = [
        (Some(3), true),
        (Some(4), false),
        (Some(0), false),
        (Some(1), false),
        (Some(2), false),
        (Some(5), false),
        (Some(101), false),
        (None, false),
    ];
    for (code, ordinary) in rows {
        assert_eq!(ordinary_exit(code), ordinary, "{code:?}");
    }
}
