// codechi:test zut
//! `READER_BUSY_TIMEOUT_SECS`: how long a reader's Kit connection waits for SQLite's lock.

use crate::database::base::reader_busy_timeout_secs::READER_BUSY_TIMEOUT_SECS;

#[test]
fn a_reader_waits_five_seconds_for_sqlites_lock() {
    assert_eq!(READER_BUSY_TIMEOUT_SECS, 5.0);
}
