//! Open a layer’s base and check whether its overlay is current.

mod currency;
mod open_layer_base;
pub use currency::{read_layer_currency, read_layer_currency_in};
pub use open_layer_base::open_layer_base;
