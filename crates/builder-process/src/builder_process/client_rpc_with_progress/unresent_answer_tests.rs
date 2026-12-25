// codechi:test zut
use super::unresent_answer::unresent_answer;
use ::builder::{BuilderRequest, UNINIT_STOPPING_MESSAGE};

#[test]
fn only_remove_index_is_answered_instead_of_sent_to_the_next_builder() {
    let remove = BuilderRequest::RemoveIndex { id: 1, root: "/r".into(), folder: None };
    let sync = BuilderRequest::Sync { id: 2, root: "/r".into(), folder: None };
    assert_eq!(unresent_answer(&remove), Some(UNINIT_STOPPING_MESSAGE));
    assert_eq!(unresent_answer(&sync), None);
}
