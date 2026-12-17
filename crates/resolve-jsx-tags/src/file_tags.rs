//! `FileTags`: one file's tag reading for the jsx-render pass (4fdda779 callback-synthesizer.ts:2648-2738).

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use ::shared_model::{Language, Node};

use resolve_jsx_files::JsxFile;
use crate::line_owners::LineOwners;
use resolve_jsx_scopes::SpanTags;

/// The file's parents and what reading their tags shares: the functions (methods, functions and components in a
/// JSX language), the line owners (#2587), the file's lines and its code (`jsx_code`, `None` where it gives up),
/// each span's tags once (`span_of`), the patterns the file destructures at its top (`destructured_at_top`), and
/// the imports map, read as the first parent's language.
pub(crate) struct FileTags<'a> {
    pub(crate) f: &'a JsxFile<'a>,
    pub(crate) fns: Vec<&'a Node>,
    pub(crate) owners: LineOwners,
    pub(crate) lines: Vec<&'a str>,
    pub(crate) code: Option<&'a str>,
    pub(crate) spans: RefCell<HashMap<String, Rc<SpanTags>>>,
    pub(crate) top_patterns: OnceCell<Vec<(isize, isize)>>,
    pub(crate) top_binds: RefCell<HashMap<String, bool>>,
    pub(crate) imports: OnceCell<HashMap<String, String>>,
    pub(crate) imports_language: Language,
}
