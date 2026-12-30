//! Resolve's integration tests: a `ReferenceResolver` with the `JsImportResolver`, over a
//! `MemoryContext` of small files and the nodes an extractor makes for them (`support`). Ported from the fork's
//! resolution.test.ts, tsconfig path alias and re-export chain cases, path-alias-overlap, import-path-spelling,
//! commonjs-require-imports, import-default-as, named-reexport-module, catch-all-path-alias,
//! workspace-package-entries, workspace-nested-globs and import-emitted-specifier; and, through the parsing kernel's
//! extractor (`support::e2e`), hand-made Objective-C, CFML (`cfml_indexed`, `cfml_receivers`) or PHP (`php_receivers`) nodes, the fork's swift-*, objc-*, cfml-* resolution
//! tests (each file names what of its fork test it leaves out), and minified-call-targets, prod-to-test-suite, fuzzy-lexical-reach and
//! fuzzy-case-sensitivity (`cross_file_visibility`, `fuzzy_matching`). `store_parity` runs the store-backed driver
//! (`resolve_store_references` over a `StoreContext` on a temp-folder store, `support::store_index`) against the
//! in-memory run on the same files; `store_refs_in_files` runs `resolve_store_references_in_files_with_progress` on
//! a store left with every reference pending (`support::pending_index`).
//!
//! Not ported, each for its reason:
//! - every `sync` case (`CodeGraph.sync`, sync-module-importers.test.ts, the sync halves of named-reexport-module and
//!   workspace-package-entries): they need the store and sync crates, and module-importers.ts leaves this feature;
//! - tsconfig-baseurl-imports 329 (a lazily loaded route and the layout around it) and 421+ (sync): route synthesis and the
//!   store and sync crates;
//! - the `.astro` page case of resolution.test.ts (#768) and its JSX-tag, route and `jsx-render` assertions: the
//!   template scans are per-framework features;
//! - Vue SFC barrel (#629): it repeats the Svelte barrel case with another file extension;
//! - import-type-modifier 76-163 (`$` bindings, a name imported from a package): the `$` case needs receiver-type
//!   inference (resolve-js-ts); the package case's out-of-repo gate is the name matcher's exact-name step
//!   (`is_js_out_of_repo_ref`), tested through `js_over_links` on calls, instantiations and imports, not on its type
//!   references;
//! - `import { default as X }` extraction (import-default-as 25-56): ported as unit tests in crates/resolve-base/src/import_text;
//! - swift-try-await-condition, swift-enum-multi-case, objc-implementation-docs, and the extraction halves of the other
//!   swift-*/objc-*/cfml-* tests: extraction, which the extract crates test;
//! - the member-type-ref filter and ranking cases of objc-member-type-refs, and CFML include cases
//!   `cfml_indexed` leaves out: resolver gaps, not yet ported;
//! - the indexed objc-* cases (real Objective-C extraction feeding resolution, a real store): left to the cross-crate integration tests; not tested here;
//! - swiftui-viewer-noise: its resolution half is in `frameworks_swift`; the viewer's effects and entry points (ui-server)
//!   are not resolution.
//!
//! The registered framework tests cover the registry and driver's framework-answer contract (`frameworks_registry`),
//! SwiftUI and UIKit (`frameworks_swift`), Vapor (`frameworks_vapor`), the Swift–Objective-C bridge
//! (`frameworks_bridge`), the Rust framework (`frameworks_rust`, `frameworks_rust_routes`, and its answers through the
//! Rust gates in `frameworks_rust_scope`), its Cargo workspace crate map (`frameworks_cargo_patterns`,
//! `frameworks_cargo_walk`, `frameworks_cargo_grammar`), using `frameworks_support` fixtures. The default registry's
//! order and `register`'s contracts are unit tests in `crates/resolve/src/frameworks/framework_registry_*_tests.rs`.
//! `sveltekit_navigation` runs SvelteKit's router and its three synthesis rows through a store index with framework
//! extraction (`support::synth_index`). Self-inheritance namesakes are covered by the name-match unit tests, including
//! `other_supertype_named_tests` and `owner_path_of_tests`, and by `frameworks_bridge`.

mod alias_may_name;
mod aliases;
mod base_url_apps;
mod catch_all;
mod case_insensitive_names;
mod cfml_indexed;
mod cfml_receivers;
mod cold_resolve_equality;
mod cold_resolve_source_equality;
mod commonjs;
mod confidence_table;
mod const_alias;
mod cpp_declared_type_includer;
mod cpp_declared_type_scope;
mod cpp_declared_type_scope_rits;
mod cpp_includer_angle_sds_rits;
mod cpp_receiver_calls;
mod config_supertypes_rits;
mod cross_file_visibility;
mod csharp_interface_overloads;
mod csharp_project_usings;
mod csharp_receivers;
mod definition_reach_ambient;
mod dart_chain_link;
mod dart_import_uri;
mod dart_prefixed_call;
mod default_imports;
mod definition_reach;
mod definition_reach_return_types;
mod export_bindings;
mod file_path_extracted_rits;
mod files_with_failed_imports_contract;
mod frameworks_bridge;
mod frameworks_cargo_grammar;
mod frameworks_cargo_patterns;
mod frameworks_cargo_walk;
mod frameworks_registry;
mod frameworks_rust;
mod frameworks_rust_routes;
mod frameworks_rust_scope;
mod frameworks_support;
mod frameworks_swift;
mod frameworks_vapor;
mod fuzzy_matching;
mod go_method_contains;
mod go_route_package_gate;
mod interface_fixture;
mod interface_override_edges;
mod js_builtin_external_rits;
mod js_default_export_parity_rits;
mod js_import_member_namesake_rits;
mod js_object_literal;
mod js_over_links;
mod js_self_target;
mod js_typed_receivers;
mod kotlin_receivers;
mod member_chains;
mod named_re_exports;
mod objc_alloc_init_chain_rits;
mod objc_indexed_rits;
mod objc_messages;
mod objc_typed_receiver_rits;
mod objc_typed_receivers;
mod parallel_store_outcomes;
mod path_spelling;
mod php_receivers;
mod project_config_per_call;
mod promoted_rits;
mod python_factory_chain;
mod python_factory_chain_rits;
mod python_fileexists_rits;
mod python_import_alias;
mod python_import_chase_rits;
mod python_module_global_rits;
mod python_module_member_rits;
mod python_ref_class_rits;
mod python_submodule_import;
mod razor_usings;
mod re_export_chains;
mod refresh_layer_synthesis_stop;
mod resolve_store_references;
mod resolve_store_references_with_progress;
mod ruby_receivers;
mod rust_associated_item_scope;
mod rust_collapsed_self_call;
mod rust_crate_path_calls;
mod rust_crate_roots;
mod rust_files_reached_by_manifests;
mod rust_enum_variant_reference;
mod rust_glob_use_items;
mod rust_lexical_scope;
mod rust_lib_name;
mod rust_lowercase_module_path;
mod rust_module_path_call;
mod rust_path_claim_rits;
mod rust_path_claim_visibility;
mod rust_path_same_file;
mod rust_prelude_scope;
mod rust_private_item_scope;
mod rust_receiver_readers;
mod rust_receivers_as_mut_chains;
mod rust_receivers_assoc_qualified_self;
mod rust_receivers_crate_path_calls;
mod rust_receivers_declared_type_scope;
mod rust_receivers_enum_assoc_fn;
mod rust_receivers_foreign_impl_calls;
mod rust_receivers_generic_bound_paths;
mod rust_receivers_impl_in_fn_body;
mod rust_receivers_loop_tuple_field_types;
mod rust_receivers_method_value_types;
mod rust_receivers_receiver_chains;
mod rust_receivers_self_associated_type;
mod rust_receivers_self_field_types;
mod rust_receivers_self_owner;
mod rust_receivers_self_path_calls;
mod rust_receivers_turbofish_calls;
mod rust_receivers_typed_receivers;
mod rust_receivers_utf16_receivers;
mod rust_receivers_wrapped_self_calls;
mod rust_receivers_written_receivers;
mod rust_review_regressions;
mod rust_shared_routing;
mod rust_trait_scope_glob;
mod rust_type_scope;
mod rust_unicode_scope;
mod rust_use_call;
mod rust_use_path_module;
mod rust_use_scopes;
mod rust_value_readers_assoc;
mod rust_value_readers_clone;
mod rust_value_readers_paths;
mod scala_receivers;
mod store_context_base_contracts;
mod store_context_fileexists_groups;
mod store_context_forget_supertypes;
mod store_context_lexical_root;
mod store_context_new;
mod spring_astro_rits;
mod store_context_objc_methods;
mod store_context_profile;
mod store_context_resolution;
mod store_context_root_target_extends;
mod store_in_batch_progress;
mod store_parity;
mod store_refs_in_files;
mod store_synthesis_graph_reads;
mod support;
mod sveltekit_navigation;
mod swift_call_shape;
mod swift_composition_continuation;
mod swift_enum_case_calls;
mod swift_external_member_ref;
mod swift_qualified_inheritance;
mod swift_static_calls;
mod swift_std_method_calls;
mod swift_try_initialized_locals;
mod swift_type_path_calls;
mod swift_type_visibility;
mod swift_wrapped_call_receivers;
mod synthesis_core;
mod synthesis_graph;
mod synthesis_interface;
mod synthesis_interface_cap;
mod synthesis_interface_js;
mod synthesis_refresh;
mod synthesis_store_entry;
mod synthesis_test_request;
mod synthesize_callback_edges;
mod synthesize_store;
mod type_receiver_kinds;
mod ts_this_field_bases_rits;
mod type_qualified_call_refs;
mod untyped_receiver_extracted_rits;
mod vbnet_projects;
mod vbnet_read_through;
mod vue_router_rits;
mod workspace_entries;
mod workspace_nested;
mod write_synthesized_edges;
mod xiu_module_path;
