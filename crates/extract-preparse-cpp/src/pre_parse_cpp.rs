//! `pre_parse_cpp`: the fork's `preParseCppSource`, C++'s `preParse`.

use extract_preparse_common::shared::{
    blank_annotation_macro_calls, blank_c_leading_attr_macros, blank_cuda_constructs, blank_lone_macro_lines,
    looks_like_cuda_source, restore_directive_lines, rewrite_foundation_enum_macros, LoneMacroRules,
};
use super::{
    blank_cpp_api_prefix_macros, blank_cpp_declarator_attribute_macros, blank_cpp_export_macros,
    blank_cpp_inline_annotation_macros, blank_cpp_inline_macros, blank_cpp_leading_attribute_macros,
    blank_cpp_pointer_annotation_macros, blank_cpp_trailing_attribute_macros, blank_metal_attributes,
    flatten_mid_statement_conditionals, normalize_cpp_com_interfaces, rewrite_cpp_access_macros,
};
use ::source_files::cpp::RawStrings;

/// The C++ source tree-sitter parses, in the fork's order: raw strings masked; Foundation enums, access macros and
/// mid-statement conditionals rewritten; then the macro blanks (COM interfaces, class-head export macros, inline
/// specifiers, `_API` prefixes, Unreal annotations, pointer, trailing and declarator attributes, markup calls, C's
/// leading attribute, C++'s leading attributes, lone macro lines); then `.metal` attributes, or CUDA constructs
/// for `.cu`/`.cuh` or CUDA-marked content; directive lines restored, raw strings put back. Offset-preserving.
pub fn pre_parse_cpp(units: &[u16], file_path: &str) -> Vec<u16> {
    let raw = RawStrings::mask(units);
    let source = flatten_mid_statement_conditionals(&rewrite_cpp_access_macros(&rewrite_foundation_enum_macros(
        &raw.masked,
    )));
    let passes: [fn(&[u16]) -> Vec<u16>; 12] = [
        normalize_cpp_com_interfaces,
        blank_cpp_export_macros,
        blank_cpp_inline_macros,
        blank_cpp_api_prefix_macros,
        blank_cpp_inline_annotation_macros,
        blank_cpp_pointer_annotation_macros,
        blank_cpp_trailing_attribute_macros,
        blank_cpp_declarator_attribute_macros,
        |u| blank_annotation_macro_calls(u, false),
        blank_c_leading_attr_macros,
        blank_cpp_leading_attribute_macros,
        |u| blank_lone_macro_lines(u, &LoneMacroRules::C),
    ];
    let mut blanked = source.clone();
    for pass in passes {
        blanked = pass(&blanked);
    }
    let lower = file_path.to_lowercase();
    if lower.ends_with(".metal") {
        blanked = blank_metal_attributes(&blanked);
    } else if lower.ends_with(".cu") || lower.ends_with(".cuh") || looks_like_cuda_source(&source) {
        blanked = blank_cuda_constructs(&blanked);
    }
    raw.restore(restore_directive_lines(&source, &blanked))
}
