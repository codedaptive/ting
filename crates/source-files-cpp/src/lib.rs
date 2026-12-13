//! C and C++ source text the passes share: the source with its raw string literals masked and restored
//! (`RawStrings`, the fork's `maskCppRawStrings`), and the string and character literal scanner (`literal_end`).

mod literal_end;
mod raw_strings;
mod raw_strings_mask;
mod raw_strings_restore;
pub use literal_end::literal_end;
pub use raw_strings::RawStrings;
