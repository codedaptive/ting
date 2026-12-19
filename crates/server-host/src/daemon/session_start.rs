use super::ClientPeers;
use crate::builder::ProjectBuilder;
use std::sync::Arc;

pub(super) fn session_start(peers: Option<&ClientPeers>, builder: Option<&Arc<dyn ProjectBuilder>>) {
    let Some(ClientPeers { control: false, launch_dir: Some(path), .. }) = peers else {
        return;
    };
    let Some(builder) = builder.cloned() else {
        return;
    };
    let path = path.clone();
    std::thread::spawn(move || builder.session_start_in(&path, None));
}
