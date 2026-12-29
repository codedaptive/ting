// codechi:test zut
use super::framework_warnings::framework_warnings;

#[test]
fn framework_warnings_names_the_recorded_frameworks_only_when_they_were_not_read() {
    for (not_read, expected) in [
        (
            true,
            vec!["frameworks not read: sparse membership not read; extracted with the frameworks recorded at the last index"],
        ),
        (false, vec![]),
    ] {
        assert_eq!(framework_warnings(not_read), expected, "not_read: {not_read}");
    }
}
