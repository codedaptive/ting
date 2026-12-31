// codechi:test zut
use super::catch_up_owed_after::catch_up_owed_after;

#[test]
fn catch_up_owed_after_failure_or_stop() {
    for (failed, stopped, files_written, expected) in [
        (true, false, 0, true),
        (true, true, 0, false),
        (true, true, 3, true),
        (false, false, 3, false),
    ] {
        assert_eq!(
            catch_up_owed_after(failed, stopped, files_written),
            expected,
            "failed={failed}, stopped={stopped}, files_written={files_written}"
        );
    }
}
