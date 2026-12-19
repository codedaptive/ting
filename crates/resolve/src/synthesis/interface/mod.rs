//! Interface overrides from the fork (4fdda779, callback-synthesizer.ts:1626-1921), Go's embedding rules and
//! promoted methods included.

mod closing_bracket;
#[cfg(test)]
mod closing_bracket_tests;
mod closing_quote;
#[cfg(test)]
mod closing_quote_tests;
mod compare_parameter_types;
#[cfg(test)]
mod compare_parameter_types_tests;
mod csharp_parameter_list;
#[cfg(test)]
mod csharp_parameter_list_tests;
mod csharp_parameter_types;
#[cfg(test)]
mod csharp_parameter_types_tests;
mod fit;
mod go_promoted_edges;
#[cfg(test)]
mod go_promoted_edges_tests;
mod go_promotions;
#[cfg(test)]
mod go_promotions_tests;
mod interface_base_methods;
#[cfg(test)]
mod interface_base_methods_tests;
#[cfg(test)]
mod interface_fixture_tests;
mod interface_method_edges;
#[cfg(test)]
mod interface_method_edges_tests;
mod interface_override_edges;
#[cfg(test)]
mod interface_override_edges_tests;
mod method_key;
mod normalize_csharp_type;
#[cfg(test)]
mod normalize_csharp_type_tests;
mod override_filter;
#[cfg(test)]
mod override_filter_tests;
mod signature_parameter_count;
#[cfg(test)]
mod signature_parameter_count_tests;
mod split_parameters;
#[cfg(test)]
mod split_parameters_tests;
mod top_level_index;
#[cfg(test)]
mod top_level_index_tests;
#[cfg(test)]
mod mod_tests;

pub use interface_override_edges::interface_override_edges;
use method_key::method_key;

mod interface_reach;
pub(crate) use interface_reach::interface_reach;

#[cfg(test)]
mod interface_reach_tests;
