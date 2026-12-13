//! Reading the method definitions a macro's expansion writes (the fork's `cppDefinitionHeads` and the helpers it
//! and the node minting use, `normalizeCppReturnType` and `stripCppTemplateArgs` from `languages/c-cpp.ts` among
//! them).

mod body_open_after;
mod definitions;
mod cpp_type_text;
mod normalize_cpp_return_type;
mod qualified_callable_at;
pub(crate) use body_open_after::body_open_after;
pub(crate) use definitions::cpp_definition_heads;
pub(crate) use cpp_type_text::cpp_type_text;
pub use normalize_cpp_return_type::normalize_cpp_return_type;
pub(crate) use qualified_callable_at::qualified_callable_at;
