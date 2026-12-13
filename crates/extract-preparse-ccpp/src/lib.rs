//! C and C++'s error-recovering language extractors, matching `cExtractor` and `cppExtractor` in languages/c-cpp.ts
//! at 4fdda779. They live here to use `pre_parse` and the macro scanner's `normalize_cpp_return_type`. The three C
//! declaration helpers `objcExtractor` imports from c-cpp.ts are public for `extract-objc`.

mod extractors;
mod c_hooks;
mod c_include_import;
mod c_language;
mod c_metadata;
mod qualified_names;
mod cpp_hooks;
mod cpp_language;
mod cpp_metadata;
mod cpp_written_class_parts;
mod declarations;
mod extract_cpp_qualified_method_name;
mod extract_cpp_receiver_type;
mod extract_cpp_return_type;
mod classification;
mod js_trimmed;
mod recover_cpp_macro_defined_name;
mod recover_mangled_cpp_name;
mod recover_single_arg_macro_defined_name;

pub use extractors::CExtractor;
pub use extractors::CppExtractor;
pub use declarations::defining_declaration;
pub use declarations::is_const_declaration;
pub use declarations::unnamed_type_variable_name;
