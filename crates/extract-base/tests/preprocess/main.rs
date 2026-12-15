mod pre_parse_kotlin;
mod rewrite_newer_kotlin_syntax;
mod blank_c_auto_inference;
mod blank_c_designated_macro_args;
mod blank_c_kernel_annotations;
mod blank_c_named_variadic_define_dots;
mod blank_c_type_keyword_args;
mod blank_c_unbalanced_conditional_branches;
mod blank_c_va_arg_type_args;
mod pre_parse_c;
mod rewrite_c_prefixed_decl_macro_initializers;
mod statement_offsets;
mod blank_cpp_api_prefix_macros;
mod blank_cpp_inline_annotation_macros;
mod flatten_mid_statement_conditionals;
mod normalize_cpp_com_interfaces;
mod pre_parse_cpp;
mod rewrite_cpp_access_macros;

fn c(text: &str) -> String {
    extract_base::preprocess::c(text).into_owned()
}

fn cpp(text: &str) -> String {
    extract_base::preprocess::cpp(text, "a.cpp").into_owned()
}
mod blank_annotation_macro_calls;
mod blank_cuda_constructs;
mod blank_lone_macro_lines;
mod rewrite_foundation_enum_macros;
mod offsets;

fn blank(s: &str) -> String {
    s.chars().map(|c| if c == '\n' || c == '\r' { c } else { ' ' }).collect()
}

fn sp(n: usize) -> String {
    " ".repeat(n)
}

fn kotlin_units(source: &str) -> Vec<u16> {
    extract_base::preprocess::kotlin(source).encode_utf16().collect()
}
