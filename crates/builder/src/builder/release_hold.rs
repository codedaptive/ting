use super::hold_key::HoldKey;
use super::release_locked_hold::release_locked_hold;
use super::service_shared::ServiceShared;

pub(super) fn release_hold(shared: &ServiceShared, key: &HoldKey, free_writer: bool) -> bool {
    release_locked_hold(shared, shared.lock(), key, free_writer)
}
