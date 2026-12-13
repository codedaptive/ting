//! CFML files (`.cfc`, `.cfm`, `.cfs`): the fork's `CfmlExtractor` (`src/extraction/cfml-extractor.ts`).

mod cfml_extractor;
mod cfml_grammar;
mod delegation;
mod expressions;
mod extract_cfml;
mod extract_tag_based;
mod members;
mod references;
mod scripts;
mod symbols;
mod tag_names;
mod types;
mod walk;
use cfml_extractor::CfmlExtractor;
use cfml_grammar::cfml_grammar;
pub use extract_cfml::extract_cfml;
use extract_cfml_blocks::TagExpression;
pub use scripts::is_bare_script_cfml;
