// codechi:test zut
use std::time::Duration;

use super::retry_delay::{retry_delay, MAX_RETRY_BACKOFF};

#[test]
fn doubles_from_the_debounce_and_stops_at_thirty_seconds() {
    let ms = Duration::from_millis;
    let delays: Vec<Duration> = (1..=5).map(|n| retry_delay(ms(25), n)).collect();
    assert_eq!(delays, [ms(25), ms(50), ms(100), ms(200), ms(400)], "the fork's 25·1,2,4,8,16 ms");
    assert_eq!(retry_delay(ms(2000), 6), MAX_RETRY_BACKOFF);
    assert_eq!(retry_delay(ms(2000), 1000), MAX_RETRY_BACKOFF, "no overflow");
    assert_eq!(MAX_RETRY_BACKOFF, Duration::from_secs(30));
}
