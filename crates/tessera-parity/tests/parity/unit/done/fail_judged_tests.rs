use std::panic::catch_unwind;

use crate::done::fail_judged;

fn zut_fail_judged() {
    for (check, failed, panics) in [("done-6", 0, false), ("done-13", 1, true), ("done-11", 3, true)] {
        let result = catch_unwind(|| fail_judged(check, failed));
        assert_eq!(result.is_err(), panics, "{check} with {failed} failed");
        if let Err(payload) = result {
            let message = payload.downcast_ref::<String>().cloned().unwrap_or_default();
            assert!(message.contains(check), "{check}: message {message:?} names the check");
            assert!(message.contains(&format!("{failed} judged FAIL")), "{check}: message {message:?} names the count");
        }
    }
}

case_table! {
    zut_fail_judged,
}
