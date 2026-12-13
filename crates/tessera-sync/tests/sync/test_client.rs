//! A test-owned builder client with an event-driven end notification.

use std::sync::mpsc::Receiver;

use ::builder_process_client::BuilderClient;

/// Declare after the owning temp tree. Teardown stops the client, kills a child past its stop wait, and waits for end.
/// Residual limit: failure to observe end within 60 s fails teardown; a stuck builder can then outlive its tree.
pub struct TestClient {
    pub client: Option<BuilderClient>,
    pub ended: Receiver<()>,
}
