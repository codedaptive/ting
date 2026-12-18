// codechi:test zit
//! `WAL_HEAL_THRESHOLD_BYTES`: the resolved `CCTING_WAL_HEAL_MB`, read once per process.

use super::resolve_wal_heal_bytes::resolve_wal_heal_bytes;
use super::wal_heal_threshold_bytes::WAL_HEAL_THRESHOLD_BYTES;

#[test]
fn is_the_environment_resolved() {
    let configured = std::env::var("CCTING_WAL_HEAL_MB").ok();
    assert_eq!(
        *WAL_HEAL_THRESHOLD_BYTES,
        resolve_wal_heal_bytes(configured.as_deref())
    );
}
