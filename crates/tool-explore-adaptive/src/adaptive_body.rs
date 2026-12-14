//! A callable body ranked once by query priority, spine order and definition line.
use ::shared_model::Node;
pub(crate) struct AdaptiveBody<'a> {
    pub node: &'a Node,
    pub priority: u8,
    pub spine_order: usize,
}
