// codechi:test zut
//! Callback fanout limit (fork 4fdda779, callback-synthesizer.ts:57).

use super::MAX_CALLBACKS_PER_CHANNEL;

#[test]
fn the_channel_cap_is_forty() {
    assert_eq!(MAX_CALLBACKS_PER_CHANNEL, 40);
}
