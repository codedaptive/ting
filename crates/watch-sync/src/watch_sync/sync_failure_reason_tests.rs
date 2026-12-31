// codechi:test zut
use super::sync_failure_reason::sync_failure_reason;
use ::shared::PROGRAM_NAME;

#[test]
fn the_text_names_ting_and_this_program_and_the_last_error() {
    assert_eq!(
        sync_failure_reason(6, "boom"),
        format!(
            "Ting auto-sync failed 6 times in a row; auto-sync disabled. Run `{PROGRAM_NAME} sync` (or install \
             git sync hooks) to refresh the graph after changes. Last error: boom"
        )
    );
}
