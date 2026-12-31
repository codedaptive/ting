// codechi:test zit
use super::builder_test_support::idle_shared;
use super::send_queue_places::send_queue_places;
use super::{BuilderPush, BuilderToServer};

mod integration {
    use super::*;

    #[test]
    fn zit_each_request_gets_its_own_place_in_list_order() {
        let (shared, recorded) = idle_shared("send-queue-places");
        send_queue_places(&shared, vec![(17, 2), (6, 0)]);
        assert_eq!(
            recorded.sent.all(),
            [
                BuilderToServer::Push(BuilderPush::Queued { request: 17, jobs_ahead: 2 }),
                BuilderToServer::Push(BuilderPush::Queued { request: 6, jobs_ahead: 0 }),
            ]
        );
    }
}
