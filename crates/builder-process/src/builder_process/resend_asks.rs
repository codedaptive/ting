use super::build_ask::BuildAsk;
use super::client_state::ClientState;

pub(super) fn resend_asks(state: &mut ClientState) -> Vec<BuildAsk> {
    let mut held: Vec<_> = state.held.iter().collect();
    held.sort_by_key(|(_, value)| *value);
    let mut asks: Vec<BuildAsk> = held
        .into_iter()
        .map(|(key, (root, folder))| BuildAsk {
            project_path: root.clone(),
            anchor_root: None,
            folder: folder.clone(),
            open: state.open_held.contains(key),
        })
        .collect();
    asks.extend(state.building.drain(..).map(|(_, ask)| ask));
    asks
}
