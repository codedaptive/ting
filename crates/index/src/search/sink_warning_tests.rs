// codechi:test zut
use super::sink_warning::sink_warning;

#[test]
fn the_warning_names_the_step_the_error_and_what_it_means_for_search_once() {
    let rows = [
        (
            "commit",
            "disk full",
            "search sidecar: commit failed (disk full); search can miss recent changes until the sidecar is rebuilt",
        ),
        (
            "rebuild",
            "search sidecar: opening /x backend error",
            "search sidecar: rebuild failed (opening /x backend error); search can miss recent changes until the \
             sidecar is rebuilt",
        ),
    ];
    for (step, err, expected) in rows {
        assert_eq!(sink_warning(step, err), expected, "row ({step:?}, {err:?})");
    }
}
