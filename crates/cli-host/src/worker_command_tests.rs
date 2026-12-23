// codechi:test zut
use super::worker_command;
use ::cli_support::test_out::SharedOut;

#[test]
fn worker_exits_silently_without_a_job() {
    for input in ["", "not JSON\n"] {
        let out = SharedOut::default();
        assert_eq!(worker_command(input.as_bytes(), out.clone()), 0, "{input:?}");
        assert_eq!(out.text(), "", "{input:?}");
    }
}
