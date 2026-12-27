mod detect_language;
mod detect_language_with;
mod extension_language;
mod extension_map;
mod extensionless;
mod has_flow_pragma;
mod has_mpeg_ts_extension;
mod is_code_file;
mod is_counted_source;
mod is_erlang_app_file;
mod is_mpeg_transport_stream;
mod is_play_routes_file;
mod is_python_script_at;
mod is_python_script_with;
mod is_shopify_liquid_json;
mod is_shopify_liquid_json_with;
mod is_source_file;
mod is_source_file_with;
mod last_dot_extension;
mod linguist_programming_extensions;
mod looks_like_cpp;
mod looks_like_objc;
mod looks_like_pascal_include;
mod mpeg_ts_min_packets;
mod mpeg_ts_packet_size;
mod mpeg_ts_sniff_bytes;
mod python_shebang;
mod shopify_theme_root;
pub use detect_language::detect_language;
pub use detect_language_with::detect_language_with;
pub use extension_map::EXTENSION_MAP;
pub(crate) use extensionless::extensionless;
pub use has_flow_pragma::has_flow_pragma;
pub use has_mpeg_ts_extension::has_mpeg_ts_extension;
pub use is_code_file::is_code_file;
pub use is_counted_source::is_counted_source;
pub use is_erlang_app_file::is_erlang_app_file;
pub use is_mpeg_transport_stream::is_mpeg_transport_stream;
pub use is_play_routes_file::is_play_routes_file;
pub(crate) use is_python_script_at::is_python_script_at;
pub(crate) use is_python_script_with::is_python_script_with;
pub use is_shopify_liquid_json::is_shopify_liquid_json;
pub use is_shopify_liquid_json_with::is_shopify_liquid_json_with;
pub use is_source_file::is_source_file;
pub use is_source_file_with::is_source_file_with;
pub use mpeg_ts_sniff_bytes::MPEG_TS_SNIFF_BYTES;
pub(crate) use python_shebang::python_shebang;
pub use shopify_theme_root::shopify_theme_root;
#[cfg(test)]
mod detect_language_tests;
#[cfg(test)]
mod detect_language_integration_tests;
#[cfg(test)]
mod detect_language_with_tests;
#[cfg(test)]
mod detect_language_inc_tests;
#[cfg(test)]
mod extension_language_tests;
#[cfg(test)]
mod extension_map_tests;
#[cfg(test)]
mod extensionless_tests;
#[cfg(test)]
mod has_flow_pragma_tests;
#[cfg(test)]
mod has_mpeg_ts_extension_tests;
#[cfg(test)]
mod is_erlang_app_file_tests;
#[cfg(test)]
mod is_mpeg_transport_stream_tests;
#[cfg(test)]
mod is_play_routes_file_tests;
#[cfg(test)]
mod is_python_script_at_tests;
#[cfg(test)]
mod is_python_script_with_tests;
#[cfg(test)]
mod is_shopify_liquid_json_tests;
#[cfg(test)]
mod is_shopify_liquid_json_with_tests;
#[cfg(test)]
mod is_code_file_tests;
#[cfg(test)]
mod is_counted_source_tests;
#[cfg(test)]
mod is_counted_source_integration_tests;
#[cfg(test)]
mod linguist_programming_extensions_tests;
#[cfg(test)]
mod is_source_file_tests;
#[cfg(test)]
mod is_source_file_integration_tests;
#[cfg(test)]
mod is_source_file_with_tests;
#[cfg(test)]
mod last_dot_extension_tests;
#[cfg(test)]
mod looks_like_cpp_tests;
#[cfg(test)]
mod looks_like_objc_tests;
#[cfg(test)]
mod looks_like_pascal_include_tests;
#[cfg(test)]
mod mpeg_ts_min_packets_tests;
#[cfg(test)]
mod mpeg_ts_packet_size_tests;
#[cfg(test)]
mod mpeg_ts_sniff_bytes_tests;
#[cfg(test)]
mod python_shebang_tests;
#[cfg(test)]
mod shopify_theme_root_tests;
