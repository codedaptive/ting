//! `client_rpc`: one request to the builder and its answer.

use std::time::Duration;

use super::client_rpc_with_progress::client_rpc_with_progress;
use super::client_shared::ClientShared;
use ::builder::BuilderRequest;
use ::watch_sync::WatchSyncError;

pub(super) const SNAPSHOT_TIMEOUT: Duration = Duration::from_secs(2);

pub(super) fn client_rpc(
    shared: &ClientShared,
    make: impl FnOnce(u64) -> BuilderRequest,
    timeout: Option<Duration>,
) -> Result<Option<serde_json::Value>, WatchSyncError> {
    client_rpc_with_progress(shared, make, timeout, None)
}
