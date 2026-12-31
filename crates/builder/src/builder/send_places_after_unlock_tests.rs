// codechi:test zit
mod integration {
    use super::super::builder_test_support::idle_shared_with;
    use super::super::send_places_after_unlock::send_places_after_unlock;
    use super::super::service_shared::ServiceShared;
    use super::super::{BuilderPush, BuilderToServer};
    use std::sync::{Arc, OnceLock, Weak};

    #[test]
    fn zit_places_arrive_in_order_with_the_state_unlocked() {
        let service = Arc::new(OnceLock::<Weak<ServiceShared>>::new());
        let target = service.clone();
        let (shared, recorded) = idle_shared_with("send-after-unlock", |options| {
            let send = options.send.clone();
            options.send = Arc::new(move |message| {
                let shared = target.get().unwrap().upgrade().unwrap();
                assert!(shared.state.try_lock().is_ok());
                assert!(shared.place_sends.try_lock().is_err());
                send(message);
            });
        });
        service.set(Arc::downgrade(&shared)).unwrap();
        send_places_after_unlock(&shared, shared.lock(), vec![(9, 2), (7, 1)]);
        let queued = |request, jobs_ahead| BuilderToServer::Push(BuilderPush::Queued { request, jobs_ahead });
        assert_eq!(recorded.sent.all(), [queued(9, 2), queued(7, 1)]);
    }
}
