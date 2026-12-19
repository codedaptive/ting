//! Go implicit interface satisfaction, the fork's go-implements pass (fork 4fdda779, callback-synthesizer.ts:869-1482
//! and go-stdlib-methods.ts): `go_implements_edges`, the `GoTypes` view it reads the Go types through, and the pure
//! helpers it matches method sets with.

mod go_declaration_text;
mod go_grpc_server_arity;
mod go_implements_edges;
mod go_list_items;
mod go_method_key;
mod go_method_names;
mod go_method_types;
mod go_signature_arity;
mod go_signature_parts;
mod go_stdlib_method_key;
mod go_stdlib_methods;
mod go_stdlib_table;
mod go_stdlib_table_io;
mod go_stdlib_table_net;
mod go_stdlib_table_other;
mod go_type_parameter_names;
mod go_types;
mod go_types_arities_fit;
mod go_types_embed_closure;
mod go_types_method_arities;
mod go_types_method_names;
mod go_types_method_types;
mod go_types_new;
mod go_types_outside;
mod go_types_own_methods;
mod go_types_types_fit;
mod go_types_wanted_arities;
mod is_go_embedding;
mod is_go_true_alias;

pub(crate) use go_grpc_server_arity::go_grpc_server_arity;
pub(crate) use go_implements_edges::go_implements_edges;
pub(crate) use go_method_key::go_method_key;
pub(crate) use go_method_types::go_method_types;
pub(crate) use go_signature_arity::go_signature_arity;
pub(crate) use go_stdlib_method_key::go_stdlib_method_key;
pub(crate) use go_stdlib_methods::go_stdlib_methods;
pub(crate) use go_type_parameter_names::go_type_parameter_names;
pub(crate) use is_go_embedding::is_go_embedding;
pub(crate) use is_go_true_alias::is_go_true_alias;

#[cfg(test)]
mod go_declaration_text_tests;
#[cfg(test)]
mod go_grpc_server_arity_tests;
#[cfg(test)]
mod go_list_items_tests;
#[cfg(test)]
mod go_method_key_tests;
#[cfg(test)]
mod go_method_types_tests;
#[cfg(test)]
mod go_signature_arity_tests;
#[cfg(test)]
mod go_signature_parts_tests;
#[cfg(test)]
mod go_stdlib_method_key_tests;
#[cfg(test)]
mod go_stdlib_methods_tests;
#[cfg(test)]
mod go_type_parameter_names_tests;
#[cfg(test)]
mod is_go_embedding_tests;
#[cfg(test)]
mod is_go_true_alias_tests;
#[cfg(test)]
mod go_implements_edges_tests;
#[cfg(test)]
mod go_implements_fixture_tests;
#[cfg(test)]
mod go_types_arities_fit_tests;
#[cfg(test)]
mod go_types_embed_closure_tests;
#[cfg(test)]
mod go_types_method_arities_tests;
#[cfg(test)]
mod go_types_method_names_tests;
#[cfg(test)]
mod go_types_method_types_tests;
#[cfg(test)]
mod go_types_new_tests;
#[cfg(test)]
mod go_types_outside_tests;
#[cfg(test)]
mod go_types_own_methods_tests;
#[cfg(test)]
mod go_types_types_fit_tests;
#[cfg(test)]
mod go_types_wanted_arities_tests;

mod go_implements_reach;
pub(crate) use go_implements_reach::go_implements_reach;

#[cfg(test)]
mod go_implements_reach_tests;

mod go_embedders;
pub(crate) use go_embedders::go_embedders;
