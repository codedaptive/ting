use super::client_rpc::SNAPSHOT_TIMEOUT;
use super::{BuilderClient, FreshnessError};
use ::builder::FreshnessCheck;

impl BuilderClient {
    pub fn check_freshness_checked_in(
        &self,
        root: &str,
        folder: Option<&str>,
    ) -> Result<FreshnessCheck, FreshnessError> {
        self.check_freshness_asked(root, folder, SNAPSHOT_TIMEOUT)
    }
}
