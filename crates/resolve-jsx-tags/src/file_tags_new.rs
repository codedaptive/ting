//! `FileTags::new`: a file's parents and their shared reads (4fdda779 callback-synthesizer.ts:2648-2701).

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;

use ::shared_model::{Node, NodeKind};

use crate::file_tags::FileTags;
use resolve_jsx_candidates::is_jsx_family;
use resolve_jsx_files::JsxFile;
use crate::line_owners::LineOwners;

impl<'a> FileTags<'a> {
    /// The file's tag reading; `None` when it holds no parent. `text` is its code where `code` is `Some`, else its
    /// content.
    pub fn new(
        f: &'a JsxFile<'a>,
        in_file: &'a [Node],
        code: Option<&'a str>,
        text: &'a str,
    ) -> Option<Self> {
        let fns: Vec<&Node> = in_file
            .iter()
            .filter(|n| matches!(n.kind, NodeKind::Method | NodeKind::Function | NodeKind::Component))
            .filter(|n| is_jsx_family(n.language))
            .collect();
        let lines: Vec<&str> = text.split('\n').collect();
        let owners = LineOwners::new(in_file, &lines);
        let first = fns.first().copied().or(owners.values.first()).or(owners.file.as_ref())?;
        let imports_language = first.language;
        Some(FileTags {
            f,
            fns,
            owners,
            lines,
            code,
            spans: RefCell::new(HashMap::new()),
            top_patterns: OnceCell::new(),
            top_binds: RefCell::new(HashMap::new()),
            imports: OnceCell::new(),
            imports_language,
        })
    }
}
