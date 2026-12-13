//! Pascal and Delphi extraction: the language configuration and hooks the generic walker reads, and the
//! hand-written extractor of Delphi form files (`.dfm`, `.fmx`).

pub use extract_pascal_forms as dfm;
pub use extract_pascal_preparse as preparse;
pub use extract_pascal_walker as pascal;
