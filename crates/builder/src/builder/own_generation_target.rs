use ::repo_state::RequiredChain;
use ::store::registry::OwnLayerKey;

pub(super) struct OwnGenerationTarget {
    pub(super) key: OwnLayerKey,
    pub(super) chain: RequiredChain,
    pub(super) pins: Vec<(String, String)>,
    pub(super) nearest: Vec<String>,
}
