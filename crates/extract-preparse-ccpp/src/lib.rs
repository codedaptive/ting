//! C and C++ recovery hooks for the grammar walker.

mod extractors;
mod c_hooks;
mod c_language;
mod c_metadata;
mod qualified_names;
mod cpp_hooks;
mod cpp_language;
mod cpp_metadata;
mod cpp_written_class_parts;
mod extract_cpp_qualified_method_name;
mod extract_cpp_receiver_type;
mod extract_cpp_return_type;
mod classification;
mod recover_cpp_macro_defined_name;
mod recover_mangled_cpp_name;
mod recover_single_arg_macro_defined_name;

pub use extractors::CExtractor;
pub use extractors::CppExtractor;
