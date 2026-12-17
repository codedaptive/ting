// codechi:test zit
use std::sync::Arc;

use super::builder_test_support::default_key;
use super::opening_hold::opening_hold;
use super::service_state::ServiceState;
use crate::{BuilderQueue, SystemClock};
use ::repo_state::git::temp_dir;

mod integration {
    use super::*;

    #[test]
    fn opening_hold_consumes_the_open_intent() {
        let dir = temp_dir("opening-hold");
        let mut state = ServiceState::new(BuilderQueue::open(&dir, Arc::new(SystemClock)).unwrap());
        let key = default_key("/r");
        for (intent, expected_open) in [(true, true), (false, false)] {
            if intent {
                state.open_intents.insert(key.clone());
            }
            let hold = opening_hold(&mut state, &key, 3);
            assert_eq!(hold.open, expected_open, "intent: {intent}");
            assert!(!state.open_intents.contains(&key), "intent: {intent}");
        }
    }
}
