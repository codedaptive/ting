// codechi:test zut
use super::is_index_stale;

macro_rules! stale_test {
    ($name:ident, $last:expr, $version:expr, $expected:expr) => {
        #[test]
        fn $name() {
            // fork index.ts:2211-2215
            assert_eq!(is_index_stale($last, $version, 28), $expected);
        }
    };
}

stale_test!(zut_no_index_old_version, None, Some(27), false);
stale_test!(zut_no_index_absent_version, None, None, false);
stale_test!(zut_absent_version, Some(1), None, true);
stale_test!(zut_older_version, Some(1), Some(27), true);
stale_test!(zut_equal_version, Some(1), Some(28), false);
stale_test!(zut_newer_version, Some(1), Some(29), false);
