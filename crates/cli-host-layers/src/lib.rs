//! Follow overlay bases and catch up stale layers in order.

mod catch_up_layers;
mod layer_bases;

pub use catch_up_layers::catch_up_layers;
pub use layer_bases::layer_bases;
