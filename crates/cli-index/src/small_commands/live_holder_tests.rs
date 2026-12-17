// codechi:test zut
use super::live_holder::live_holder;
use std::cell::RefCell;

#[test]
fn zut_invalid_nonpositive_and_oversized_pids_are_stale() {
    for raw in ["stale\n", "", "0", "-5", "4294967296", "9007199254740992"] {
        assert_eq!(live_holder(raw, &|_| panic!("foreign check for {raw:?}"), &|_| panic!("liveness check for {raw:?}")), None, "{raw:?}");
    }
}

#[test]
fn zut_parse_int_accepts_prefix_whitespace_and_sign() {
    for (raw, pid) in [("12abc", 12), (" 42\n", 42), ("+17tail", 17)] {
        assert_eq!(live_holder(raw, &|_| false, &|p| p == pid), Some(pid), "{raw:?}");
    }
}

#[test]
fn zut_dead_process_is_stale() {
    assert_eq!(live_holder("42", &|_| false, &|_| false), None);
}

#[test]
fn zut_mode_less_foreign_record_is_decoded_before_liveness() {
    let seen = RefCell::new(None);
    let result = live_holder("42\n{\"pid\":42,\"root\":\"/elsewhere\",\"dirId\":\"d\",\"dbId\":\"b\"}", &|info| {
        *seen.borrow_mut() = Some((info.pid, info.root.clone(), info.mode.clone()));
        true
    }, &|_| true);
    assert_eq!(result, None);
    assert_eq!(*seen.borrow(), Some((42, Some("/elsewhere".into()), "".into())));
}

#[test]
fn zut_malformed_or_incomplete_record_leaves_pid_to_decide() {
    for raw in ["42\nnot json", "42\n{}", "42\nnull"] {
        assert_eq!(live_holder(raw, &|_| panic!("invalid record decoded"), &|pid| pid == 42), Some(42));
    }
}

#[test]
fn zut_local_record_defers_to_liveness() {
    assert_eq!(live_holder("42\n{\"pid\":42,\"mode\":\"builder\"}", &|_| false, &|_| false), None);
    assert_eq!(live_holder("42\n{\"pid\":42,\"mode\":\"builder\"}", &|_| false, &|pid| pid == 42), Some(42));
}
