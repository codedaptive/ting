// codechi:test zut
use super::lock_contention_reason::lock_contention_reason;
use ::shared::PROGRAM_NAME;

#[test]
fn the_text_names_ting_and_this_program() {
    assert_eq!(
        lock_contention_reason(),
        format!(
            "Ting file lock held by another process past the retry budget; auto-sync disabled. Run \
             `{PROGRAM_NAME} sync` once the other writer finishes (or install git sync hooks) to refresh the graph."
        )
    );
}
