//! Go implements for reference resolution.

mod go_declaration_text;
mod go_grpc_server_arity;
mod go_implements_edges;
mod go_list_items;
mod go_method_names;
mod go_method_types;
mod go_signature_parts;
mod go_type_parameter_names;
mod go_types;
mod go_types_arities_fit;
mod go_types_embed_closure;
mod go_types_method_arities;
mod go_types_method_names;
mod go_types_method_types;
mod go_types_outside;
mod go_types_own_methods;
mod go_types_types_fit;
mod is_go_embedding;
mod is_go_true_alias;

pub use go_implements_edges::go_implements_edges;
pub use is_go_embedding::is_go_embedding;
