//! `BuilderClient::start`: run the builder and keep it running.

use std::sync::{Arc, Mutex};

use super::client_shared::ClientShared;
use super::spawn_builder::spawn_builder;
use super::supervise::supervise;
use super::{BuilderClient, BuilderClientOptions};

impl BuilderClient {
    /// Starts the builder child now and the thread that restarts it until `stop`. Never fails: a builder that cannot
    /// be started is logged and tried again after the backoff, and requests meanwhile answer as failed.
    pub fn start(options: BuilderClientOptions) -> BuilderClient {
        let shared = Arc::new(ClientShared::new(options));
        spawn_builder(&shared, &mut shared.lock());
        let supervising = shared.clone();
        let supervisor = std::thread::Builder::new()
            .name("ting-builder-supervisor".into())
            .spawn(move || supervise(supervising));
        let supervisor = match supervisor {
            Ok(handle) => Some(handle),
            Err(e) => {
                shared.log(&format!("could not start the index builder's restart thread: {e}"));
                None
            }
        };
        BuilderClient { shared, supervisor: Mutex::new(supervisor) }
    }
}
