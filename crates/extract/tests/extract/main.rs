//! Integration tests for extraction and discovery: each of the kernel's 20 languages extracts a fixture taken from the
//! fork's `__tests__/fixtures` (commit f2b04c92) to the nodes, edges and references pinned in `golden/`; XML, yaml,
//! twig and properties files, the Vue, Svelte, Astro and Razor components, and the Liquid templates and Shopify JSON
//! templates from the fork's tests through `extract_markup_file` (`markup_fixtures`, `sfc_fixtures`,
//! `liquid_fixtures`; `jsonc_crate_comparison` shows why that JSON is not read with the `jsonc-parser` crate); and
//! file discovery over throwaway trees and git repos built in each test, against the file sets the fork's tests pin.
//! Project-config tests exercise the public loaders, shared cache and opt-in writer, passing loaded settings to
//! discovery and language detection; deprioritize coverage validates patterns, not ranking consumers. Scan statistics
//! and progress (`scan_stats_*`, `scan_progress_*`) exercise `scan_directory_with_options` on the git path and the
//! walk: the fork's #1502 and #1910 scan tests ported, the extension tally, links, exclusions, and the progress callback.
//! Erlang tests exercise the grammar-driven route through `extract_markup_file`: fork extraction cases, ordered
//! goldens excluding only duration/timestamps, and extraction preconditions for resolution, not resolved edges.
//! Nix tests exercise its grammar-driven extraction, routing, and extraction preconditions for resolution.
//! Solidity tests cover fork extraction cases and the extraction preconditions for resolution.
//! COBOL tests cover program structure, copybooks, references, and source formats.
//! Discovery and scan fixture lifecycle tests cover cleanup, overlapping roots and Git configuration isolation.
//! Deferred kernel files exercise the Swift, Rust, C/C++ and C# walker fallback against fork goldens
//! and the `fallback_only` mark; the Swift `try await` case also has a live test against Tessera's own answer.
//! `c_statement_macro_names` checks references for selected C statement macros and extraction of their contexts.
//! VB.NET tests exercise grammar-driven extraction and scanner-backed syntax.
//! A kernel parse past its budget returns the fork's timeout answer.

mod arkts_calls;
mod arkts_golden;
mod c_statement_macro_names;
mod cobol_copybooks;
mod cobol_format;
mod cobol_program;
mod cobol_refs;
mod cobol_support;
mod defer_corpus;
mod defer_fallback;
mod defer_fallback_ccpp;
mod defer_fallback_csharp;
mod defer_fallback_rust;
mod discovery_git_repos;
mod discovery_scope;
mod discovery_support;
mod discovery_support_tests;
mod discovery_walk;
mod discovery_workspaces;
mod erlang_behaviour;
mod erlang_calls;
mod erlang_detection;
mod erlang_errors;
mod erlang_escript_app;
mod erlang_functions;
mod erlang_golden;
mod erlang_macros;
mod erlang_records_imports;
mod erlang_resolution_preconditions;
mod erlang_support;
mod file_source_parity;
mod golden_case;
mod jsonc_crate_comparison;
mod kernel_fixtures;
mod liquid_fixtures;
mod markup_fixtures;
mod nix_extraction;
mod nix_resolution_preconditions;
mod nix_routing;
mod nix_support;
mod parse_budget_timeout;
mod project_config_cache;
mod project_config_deprioritize;
mod project_config_exclude;
mod project_config_extension_mapping;
mod project_config_include;
mod project_config_include_ignored;
mod project_config_support;
mod python_shebang;
mod rust_macro_calls;
mod scan_progress_events;
mod scan_progress_include;
mod scan_stats_exclusions;
mod scan_stats_extensions;
mod scan_stats_links;
mod scan_stats_support;
mod scan_stats_support_tests;
mod scan_stats_upstream;
mod sfc_fixtures;
mod solidity_extraction;
mod solidity_golden;
mod solidity_resolution_preconditions;
mod solidity_support;
mod tree_sitter_timed;
mod vbnet_bodies;
mod vbnet_creation;
mod vbnet_extraction;
mod vbnet_metadata;
mod vbnet_preconditions;
mod vbnet_reads;
mod vbnet_keywords;
mod vbnet_scanner;
mod vbnet_support;
