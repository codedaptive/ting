//! `pre_parse_c`: the fork's `preParseCSource`, C's `preParse`.

use extract_preparse_common::shared::{
    blank_annotation_macro_calls, blank_c_leading_attr_macros, blank_cuda_constructs, blank_lone_macro_lines,
    looks_like_cuda_source, restore_directive_lines, rewrite_foundation_enum_macros, LoneMacroRules,
};
use super::{
    blank_c_auto_inference, blank_c_cplusplus_guard_bodies, blank_c_designated_macro_args, blank_c_kernel_annotations,
    blank_c_named_variadic_define_dots, blank_c_parameterized_annotation_macros, blank_c_prefixed_decl_macros,
    blank_c_sandwiched_annotations, blank_c_statement_macro_calls, blank_c_trailing_param_attr_macros,
    blank_c_type_keyword_args, blank_c_unbalanced_conditional_branches, blank_c_va_arg_type_args,
    rewrite_c_prefixed_decl_macro_initializers,
};
use ::source_model::cpp::RawStrings;

/// The C source tree-sitter parses, in the fork's order: raw strings masked; Foundation enums rewritten;
/// `__cplusplus` guard bodies, kernel annotations and designated macro arguments blanked; then sandwiched
/// annotations, C23 `auto`, parameterized annotations, type-keyword arguments, `va_arg` types, prefixed declaration
/// macros (blanked, or rewritten with an initializer), markup calls (return-type macros kept), trailing parameter
/// attributes, statement macro calls (whose names may be kept), lone macro lines and leading attribute macros;
/// CUDA constructs when the text carries a CUDA marker; directive lines restored; then the named-variadic dots and the conditional-group collapse,
/// which edit directive lines on purpose; raw strings put back.
pub fn pre_parse_c(units: &[u16]) -> Vec<u16> {
    let raw = RawStrings::mask(units);
    let source = rewrite_foundation_enum_macros(&raw.masked);
    let passes: [fn(&[u16]) -> Vec<u16>; 15] = [
        blank_c_cplusplus_guard_bodies,
        blank_c_kernel_annotations,
        blank_c_designated_macro_args,
        blank_c_sandwiched_annotations,
        blank_c_auto_inference,
        blank_c_parameterized_annotation_macros,
        blank_c_type_keyword_args,
        blank_c_va_arg_type_args,
        blank_c_prefixed_decl_macros,
        rewrite_c_prefixed_decl_macro_initializers,
        |u| blank_annotation_macro_calls(u, true),
        blank_c_trailing_param_attr_macros,
        blank_c_statement_macro_calls,
        |u| blank_lone_macro_lines(u, &LoneMacroRules::C),
        blank_c_leading_attr_macros,
    ];
    let mut blanked = source.clone();
    for pass in passes {
        blanked = pass(&blanked);
    }
    if looks_like_cuda_source(&blanked) {
        blanked = blank_cuda_constructs(&blanked);
    }
    let restored = restore_directive_lines(&source, &blanked);
    raw.restore(blank_c_unbalanced_conditional_branches(&blank_c_named_variadic_define_dots(&restored)))
}
