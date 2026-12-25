use ::builder::{BuilderRequest, UNINIT_STOPPING_MESSAGE};

pub(super) fn unresent_answer(request: &BuilderRequest) -> Option<&'static str> {
    matches!(request, BuilderRequest::RemoveIndex { .. }).then_some(UNINIT_STOPPING_MESSAGE)
}
