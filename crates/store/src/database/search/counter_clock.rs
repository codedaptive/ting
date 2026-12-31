use std::time::{SystemTime, UNIX_EPOCH};

pub(in crate::database) fn counter_clock() -> (u64, i64) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| u64::try_from(elapsed.as_micros()).unwrap_or(u64::MAX))
        .unwrap_or(0);
    (now.max(1), i64::try_from(now / 1_000).unwrap_or(i64::MAX))
}
