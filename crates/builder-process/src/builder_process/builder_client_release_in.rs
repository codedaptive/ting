use super::client_key::client_key;
use super::client_rpc::client_rpc;
use super::BuilderClient;
use ::builder::BuilderRequest;

impl BuilderClient {
    pub fn release_in(&self, root: &str, folder: Option<&str>) {
        let key = client_key(root, folder);
        let up = {
            let mut state = self.shared.lock();
            state.held.remove(&key);
            state.open_held.remove(&key);
            state.building.retain(|(k, _)| k != &key);
            state.fresh.remove(&key);
            state.up
        };
        if !up {
            return;
        }
        let _ = client_rpc(
            &self.shared,
            |id| BuilderRequest::Release { id, root: root.to_string(), folder: folder.map(str::to_string) },
            Some(self.shared.options.timings.stop_wait),
        );
        self.shared.lock().fresh.remove(&key);
    }
}
