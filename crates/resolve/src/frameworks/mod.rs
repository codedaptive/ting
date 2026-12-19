//! Framework registry, scoped resolution and extraction for Express, Svelte, SvelteKit navigation, Vue Router, Astro,
//! Spring, Go, Rust, ASP.NET, Swift and the Swift–Objective-C bridge, CICS transaction hops for COBOL, and scoped
//! resolution for Terraform, with the href readers and route tables the SvelteKit and Vue Router resolvers and the
//! SvelteKit synthesizers share.

pub mod applicable_frameworks;
mod aspnet;
mod astro;
mod cics;
pub mod extract_frameworks;
mod express;
mod extract_tail_ident;
mod framework_attempt;
mod framework_extraction_result;
mod framework_registry;
mod framework_registry_all;
mod framework_registry_default;
mod framework_registry_detect;
mod framework_registry_get;
mod framework_registry_register;
mod framework_resolver;
mod framework_result;
mod go;
mod href;
mod is_name_pick_eligible;
mod is_name_pick_eligible_with_rust;
mod is_truthy;
mod line_at;
pub(crate) mod now_millis;
pub(crate) mod object_literal;
mod package_deps;
mod pick_by_name_and_kind;
pub mod resolving_frameworks;
mod route_node;
mod route_table;
mod rust;
mod source_site;
mod spring;
mod svelte;
mod sveltekit_router;
mod swift;
mod swift_objc;
mod terraform;
mod utf16_width;
mod vue_router;
pub use applicable_frameworks::applicable_frameworks;
pub use extract_frameworks::extract_frameworks;
pub(crate) use framework_attempt::FrameworkAttempt;
pub use framework_extraction_result::FrameworkExtractionResult;
pub use framework_registry::FrameworkRegistry;
pub use framework_resolver::FrameworkResolver;
pub(crate) use href::{read_string_at, to_href, HrefLiteral, HOLE};
pub use resolving_frameworks::resolving_frameworks;
pub(crate) use route_table::{destinations_for_href, routes_for_file, HrefDestination, RouteTable};
pub(crate) use sveltekit_router::sveltekit_table;
#[cfg(test)]
mod applicable_frameworks_tests;
#[cfg(test)]
mod extract_frameworks_tests;
#[cfg(test)]
mod extract_tail_ident_tests;
#[cfg(test)]
mod framework_registry_all_tests;
#[cfg(test)]
mod framework_registry_default_tests;
#[cfg(test)]
mod framework_registry_detect_tests;
#[cfg(test)]
mod framework_registry_get_tests;
#[cfg(test)]
mod framework_registry_register_tests;
#[cfg(test)]
mod framework_resolver_tests;
#[cfg(test)]
mod framework_result_tests;
#[cfg(test)]
mod is_name_pick_eligible_tests;
#[cfg(test)]
mod is_name_pick_eligible_with_rust_tests;
#[cfg(test)]
mod is_truthy_tests;
#[cfg(test)]
mod line_at_tests;
#[cfg(test)]
mod now_millis_tests;
#[cfg(test)]
mod pick_by_name_and_kind_tests;
#[cfg(test)]
mod resolving_frameworks_tests;
#[cfg(test)]
mod route_node_tests;
#[cfg(test)]
mod source_site_tests;
#[cfg(test)]
pub(crate) mod test_support;
#[cfg(test)]
mod utf16_width_tests;
