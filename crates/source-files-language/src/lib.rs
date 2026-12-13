//! Language detection from a path and, when given, the file's bytes: the fork's `detectLanguage`, `isSourceFile`,
//! `EXTENSION_MAP` and the MPEG-TS check (`src/extraction/grammars.ts`). Which detected languages the kernel extracts
//! is `KERNEL_LANGUAGES`; the rest are `TS_SIDE_LANGUAGES`.

mod detect_language;
mod extension_language;
mod extension_map;
mod has_flow_pragma;
mod has_mpeg_ts_extension;
mod is_code_file;
mod is_counted_source;
mod is_erlang_app_file;
mod is_mpeg_transport_stream;
mod is_play_routes_file;
mod is_shopify_liquid_json;
mod is_source_file;
mod last_dot_extension;
mod linguist_programming_extensions;
mod looks_like_cpp;
mod looks_like_objc;
mod looks_like_pascal_include;
mod shopify_theme_root;
pub use detect_language::detect_language;
pub use extension_map::EXTENSION_MAP;
pub use has_flow_pragma::has_flow_pragma;
pub use has_mpeg_ts_extension::has_mpeg_ts_extension;
pub use is_code_file::is_code_file;
pub use is_counted_source::is_counted_source;
pub use is_erlang_app_file::is_erlang_app_file;
pub use is_mpeg_transport_stream::is_mpeg_transport_stream;
pub use is_mpeg_transport_stream::MPEG_TS_SNIFF_BYTES;
pub use is_play_routes_file::is_play_routes_file;
pub use is_shopify_liquid_json::is_shopify_liquid_json;
pub use is_source_file::is_source_file;
pub use shopify_theme_root::shopify_theme_root;
