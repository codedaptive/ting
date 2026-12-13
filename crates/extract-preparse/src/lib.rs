//! Source preparation, language walkers, C++ macro methods and C function-pointer sweeps.

pub use extract_preparse_ccpp as ccpp;
pub use extract_preparse_csharp as csharp;
pub use extract_preparse_kotlin as kotlin;
pub use extract_preparse_pointers::*;

/// Methods defined by macros in a C++ file.
pub mod cppmacro {
    pub use extract_preparse_methods::append_cpp_macro_methods;
}

/// The text the grammar reads for each language.
pub mod preparse {
    pub use extract_preparse_common::pre_parse_objc;
    pub use extract_preparse_text::pre_parse;
}
