use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;

pub(super) fn clear_layer_failure(shared: &ServiceShared, key: &HoldKey) {
    shared.lock().layer_failures.remove(key);
}
