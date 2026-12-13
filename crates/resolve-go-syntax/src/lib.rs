//! Go syntax for reference resolution.

mod go_chain_link;
mod go_chain_link_kind;
mod go_chain_links;
mod go_closing_bracket;
mod go_header_value_end;
mod go_is_slice_index;
mod go_named_type;
mod go_normalize_type;
mod go_result_text;
mod go_split_top_level;
mod go_type_param_list;
mod go_type_text_end;
mod go_value_is_call;
mod is_go_type_literal;

pub use go_chain_link::GoChainLink;
pub use go_chain_link_kind::GoChainLinkKind;
pub use go_chain_links::go_chain_links;
pub use go_closing_bracket::go_closing_bracket;
pub use go_header_value_end::go_header_value_end;
pub use go_is_slice_index::go_is_slice_index;
pub use go_named_type::go_named_type;
pub use go_normalize_type::go_normalize_type;
pub use go_result_text::go_result_text;
pub use go_split_top_level::go_split_top_level;
pub use go_type_param_list::go_type_param_list;
pub use go_type_text_end::go_type_text_end;
pub use go_value_is_call::go_value_is_call;
pub use is_go_type_literal::is_go_type_literal;
