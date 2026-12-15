//! C++'s passes (the C++-only blanks and rewrites of the fork's `languages/c-cpp.ts`) and its pipeline,
//! `pre_parse_cpp`.

mod blank_cpp_api_prefix_macros;
mod blank_cpp_declarator_attribute_macros;
mod blank_cpp_export_macros;
mod blank_cpp_inline_annotation_macros;
mod blank_cpp_inline_macros;
mod blank_cpp_leading_attribute_macros;
mod blank_cpp_pointer_annotation_macros;
mod blank_cpp_trailing_attribute_macros;
mod blank_metal_attributes;
mod closes_parameter_list;
mod template_arguments;
mod flatten_mid_statement_conditionals;
mod follows_declared_name;
mod keywords;
mod leading_declaration_follows;
mod leaves_statement_open;
mod normalize_cpp_com_interfaces;
mod pre_parse_cpp;
mod rewrite_cpp_access_macros;
pub(crate) use blank_cpp_api_prefix_macros::blank_cpp_api_prefix_macros;
pub(crate) use blank_cpp_declarator_attribute_macros::blank_cpp_declarator_attribute_macros;
pub(crate) use blank_cpp_export_macros::blank_cpp_export_macros;
pub(crate) use blank_cpp_inline_annotation_macros::blank_cpp_inline_annotation_macros;
pub(crate) use blank_cpp_inline_macros::blank_cpp_inline_macros;
pub(crate) use blank_cpp_leading_attribute_macros::blank_cpp_leading_attribute_macros;
pub(crate) use blank_cpp_pointer_annotation_macros::blank_cpp_pointer_annotation_macros;
pub(crate) use blank_cpp_trailing_attribute_macros::blank_cpp_trailing_attribute_macros;
pub(crate) use blank_metal_attributes::blank_metal_attributes;
pub(crate) use closes_parameter_list::closes_parameter_list;
pub(crate) use template_arguments::cpp_angle_args_end;
pub(crate) use flatten_mid_statement_conditionals::flatten_mid_statement_conditionals;
pub(crate) use follows_declared_name::follows_declared_name;
pub(crate) use keywords::is_cpp_keyword;
pub(crate) use keywords::is_cpp_paren_keyword;
pub(crate) use keywords::is_cpp_type_keyword;
pub(crate) use leading_declaration_follows::leading_declaration_follows;
pub(crate) use leaves_statement_open::leaves_statement_open;
pub(crate) use normalize_cpp_com_interfaces::normalize_cpp_com_interfaces;
pub use pre_parse_cpp::pre_parse_cpp;
pub(crate) use rewrite_cpp_access_macros::rewrite_cpp_access_macros;
pub(crate) use template_arguments::skip_cpp_angle_args;

use source_model::js::is_js_space;

fn skip(code: &[u8], mut i: usize) -> usize {
    while i < code.len() && is_js_space(code[i]) {
        i += 1;
    }
    i
}
