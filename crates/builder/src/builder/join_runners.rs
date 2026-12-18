use std::thread::JoinHandle;

use super::service_shared::ServiceShared;

pub(super) fn join_runners(shared: &ServiceShared, handles: Vec<JoinHandle<()>>) {
    #[cfg(not(test))]
    let _ = shared;
    for handle in handles {
        let _ = handle.join();
        #[cfg(test)]
        {
            shared.lock().runners_joined += 1;
        }
    }
}
