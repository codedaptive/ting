//! C#'s error-recovering language extractor, matching `csharpExtractor` in languages/csharp.ts at 4fdda779.
//! It lives here to use `pre_parse`, which blanks `#if`/`#elif`/`#else`/`#endif` lines so the grammar sees every
//! conditional branch.

mod csharp_extractor;
mod csharp_hooks;
mod csharp_language;
mod csharp_metadata;

pub use csharp_extractor::CsharpExtractor;
