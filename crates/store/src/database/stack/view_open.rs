use super::LayerView;

pub enum ViewOpen {
    Opened(LayerView),
    NoCurrentGeneration,
    PinUnavailable { identity: String },
    ChainMismatch { pins: usize, chain: usize },
}
