//! `<cfquery>` SQL bodies (the fork's `src/extraction/languages/cfquery.ts`): only the calls in their `#hash#`
//! expressions are extracted.

mod cfquery_extractor;
mod cfquery_language;
pub use cfquery_extractor::CfqueryExtractor;
