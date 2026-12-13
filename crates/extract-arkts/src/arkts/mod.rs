//! ArkTS (`.ets`) for the shared native tree-sitter walker: TypeScript's configuration, with `@Component` structs,
//! build()-DSL component and attribute calls, and decorator names on the declarations they mark.

mod arkts_extractor;
mod arkts_hooks;
mod arkts_language;
mod arkts_metadata;
mod arkui_call;
mod chained_call;
mod collect_decorator_names;
mod component_call;
mod detached_attribute;
mod emit_attribute;
pub use arkts_extractor::ArktsExtractor;
