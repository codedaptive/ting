use super::service_shared::ServiceShared;
use super::{BuilderPush, BuilderToServer};

pub(super) fn send_queue_places(shared: &ServiceShared, due: Vec<(u64, u32)>) {
    for (request, jobs_ahead) in due {
        (shared.options.send)(&BuilderToServer::Push(BuilderPush::Queued { request, jobs_ahead }));
    }
}
