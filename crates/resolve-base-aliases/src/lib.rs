//! Project import-path aliases (fork `path-aliases.ts`): `compilerOptions.paths` and `baseUrl` of the tsconfig or
//! jsconfig, with `extends` chains, applied to an import specifier.

mod alias_and_base_url_candidates;
mod alias_map;
mod alias_pattern;
mod apply_aliases;
mod effective_options;
mod lexical_root_relative;
mod load_effective_options;
mod load_nearest_aliases;
mod load_project_aliases;
mod resolve_extends_target;
mod root_relative_candidate;
mod split_wildcard;
mod walk_up_steps;
pub use alias_and_base_url_candidates::alias_and_base_url_candidates;
pub use alias_map::AliasMap;
pub use alias_pattern::AliasPattern;
pub use apply_aliases::apply_aliases;
pub use load_nearest_aliases::load_nearest_aliases;
pub use load_project_aliases::load_project_aliases;
