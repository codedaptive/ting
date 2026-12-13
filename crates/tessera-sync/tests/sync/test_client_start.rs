//! Start a test client and retain an end notifier in its shared options.

use std::sync::{mpsc, Arc};

use ::builder_process_client::BuilderClient;
use ::builder_process_client::BuilderClientOptions;

use crate::test_client::TestClient;

impl TestClient {
    pub fn start(mut options: BuilderClientOptions) -> TestClient {
        let (end, ended) = mpsc::channel::<()>();
        let log = options.log.clone();
        options.log = Arc::new(move |line: &str| {
            // The client's reader owns its shared options until it has reaped the child. Dropping the last options
            // drops this sender, which is an end event even when the child wrote no final diagnostic line.
            let _keep_until_end = &end;
            log(line);
        });
        TestClient { client: Some(BuilderClient::start(options)), ended }
    }
}
