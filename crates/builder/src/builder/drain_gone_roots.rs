use std::sync::Arc;
use std::time::Duration;

use super::drop_gone_roots::drop_gone_roots;
use super::service_shared::ServiceShared;

const RECHECK: Duration = Duration::from_secs(1);

pub(super) fn drain_gone_roots(shared: Arc<ServiceShared>) {
    let mut state = shared.lock();
    while !state.stopping {
        if state.gone_roots.is_empty() {
            state = shared.wait(state, RECHECK);
            continue;
        }
        state = drop_gone_roots(&shared, state);
    }
}
