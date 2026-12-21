// codechi:test zut
use super::ordinary_exit::ordinary_exit;

#[test]
fn only_the_idle_and_job_deadline_codes_are_ordinary() {
    let rows = [
        (Some(3), true),
        (Some(4), true),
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
