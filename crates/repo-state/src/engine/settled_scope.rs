use super::{LayerScope, PlainScope};

pub(crate) enum SettledScope {
    Layer(LayerScope),
    Plain(PlainScope),
}
