//! Interface for reference resolution.

mod closing_bracket;
mod closing_quote;
mod compare_parameter_types;
mod csharp_parameter_list;
mod csharp_parameter_types;
mod fit;
mod go_promoted_edges;
mod go_promotions;
mod interface_base_methods;
mod interface_method_edges;
mod interface_override_edges;
mod method_key;
mod normalize_csharp_type;
mod override_filter;
mod signature_parameter_count;
mod split_parameters;
mod top_level_index;

pub use interface_override_edges::interface_override_edges;
