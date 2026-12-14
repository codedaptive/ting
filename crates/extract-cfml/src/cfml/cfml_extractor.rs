//! The fork's `CfmlExtractor` state (cfml-extractor.ts): one per file.

use super::TagExpression;
use ::kernel::ids::NodeIdAllocator;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;

/// `language` is the file's detected language, `Cfml` for `.cfc`/`.cfm` and `Cfscript` for `.cfs`: both switch
/// dialect inside, and it only says which language the nodes and references are stamped with. `now` is the one
/// `updated_at` stamp of the nodes the tag walk makes.
pub(crate) struct CfmlExtractor<'a> {
    pub(super) file_path: &'a str,
    pub(super) source: &'a str,
    pub(super) language: Language,
    pub(super) line_starts: Vec<usize>,
    pub(super) result: ExtractionResult,
    pub(super) node_ids: NodeIdAllocator,
    pub(super) tag_expressions: Vec<TagExpression>,
    pub(super) now: i64,
    /// The base parse timeout of the tag-based parse, in milliseconds; `None` leaves that parse unbounded.
    pub(super) parse_timeout_ms: Option<u32>,
}

impl<'a> CfmlExtractor<'a> {
    pub(crate) fn new(file_path: &'a str, source: &'a str, language: Language, now: i64) -> Self {
        CfmlExtractor {
            file_path,
            source,
            language,
            line_starts: ::kernel::textutil::line_starts(source),
            result: ExtractionResult::default(),
            node_ids: NodeIdAllocator::default(),
            tag_expressions: Vec::new(),
            now,
            parse_timeout_ms: None,
        }
    }
}
