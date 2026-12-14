//! `extract_cfml`: the fork's `CfmlExtractor.extract` (cfml-extractor.ts).

use super::{is_bare_script_cfml, CfmlExtractor};
use ::extract_base::markup::now_ms;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::source_files_limits::parse_timeout_ms;
use std::time::Instant;

/// The extraction of the CFML file `file_path` with text `source`. tree-sitter-cfml splits CFML into a tag grammar
/// (`<cfcomponent>`, `<cffunction>`, HTML) and the cfscript grammar (modern `component { … }`); the cfml grammar
/// leaves script content opaque for an editor to re-parse, so this re-parses it: a bare-script file
/// (`is_bare_script_cfml`) goes wholesale to cfscript, any other is walked tag by tag, its `<cfscript>` and
/// `<cfquery>` bodies and the expressions written in its tags extracted through their own grammars. `language`
/// (`Cfml` for `.cfc`/`.cfm`, `Cfscript` for `.cfs`) is stamped on every node and reference. `duration_ms` is the
/// wall time of the whole call.
pub fn extract_cfml(file_path: &str, source: &str, language: Language) -> ExtractionResult {
    let started = Instant::now();
    let mut extractor = CfmlExtractor::new(file_path, source, language, now_ms());
    // The tag-based parse is held to the fork's per-file budget from CCTING_PARSE_TIMEOUT_MS.
    extractor.parse_timeout_ms = Some(parse_timeout_ms());
    if is_bare_script_cfml(source) {
        extractor.extract_bare_script();
    } else {
        extractor.extract_tag_based();
    }
    let mut result = extractor.result;
    result.duration_ms = started.elapsed().as_secs_f64() * 1000.0;
    result
}
