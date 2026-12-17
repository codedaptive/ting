// codechi:test zut
use super::tri_flag::tri_flag;
use ::kernel::buffers::BoolFlags;
use ::kernel::buffers::FLAG_IS_ABSTRACT;
use ::kernel::buffers::FLAG_IS_ASYNC;
use ::kernel::buffers::FLAG_IS_EXPORTED;
use ::kernel::buffers::FLAG_IS_STATIC;

#[test]
fn unset_pair_is_none() {
    let flags = BoolFlags::default();
    assert_eq!(tri_flag(flags.0, FLAG_IS_EXPORTED), None);
}

#[test]
fn each_pair_reads_present_and_value_independently() {
    let mut flags = BoolFlags::default();
    flags.set(FLAG_IS_EXPORTED, false);
    flags.set(FLAG_IS_ASYNC, true);
    flags.set(FLAG_IS_ABSTRACT, true);
    assert_eq!(tri_flag(flags.0, FLAG_IS_EXPORTED), Some(false));
    assert_eq!(tri_flag(flags.0, FLAG_IS_ASYNC), Some(true));
    assert_eq!(tri_flag(flags.0, FLAG_IS_STATIC), None);
    assert_eq!(tri_flag(flags.0, FLAG_IS_ABSTRACT), Some(true));
}
