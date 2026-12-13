use cli_index_holder::live_holder;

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
fn zut_malformed_or_incomplete_record_leaves_pid_to_decide() {
    for raw in ["42\nnot json", "42\n{}", "42\nnull"] {
        assert_eq!(live_holder(raw, &|_| panic!("invalid record decoded"), &|pid| pid == 42), Some(42));
    }
}
