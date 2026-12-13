//! `TsFieldMemo`: what the TS/JS `this`-field walk reads, kept for one resolver.

use std::collections::{HashMap, VecDeque};
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};
use crate::ts_field_line::TsFieldLine;
use ::shared::{Language, Node};
use std::sync::PoisonError;

/// How many class ranges' lines `class_lines` keeps (fork `TS_CLASS_LINES_KEEP`, `name-matcher.ts:30099`, which
/// counts classes): a minified file's class can be its whole text, so only the latest are kept.
pub(crate) const TS_CLASS_LINES_KEEP: usize = 32;

/// The fork's per-context memos of the `this`-field walk (`name-matcher.ts` at 4fdda779): `tsClassDecl`'s lines
/// (:30097-30125), `tsFieldDeclaration`'s answers (:30312-30326) and `tsNamedClass`'s (:30919-30938). Each answer is
/// stored only where it is the same however the walk reached it, so a memo never changes one. No lock is held while
/// an answer is worked out: the walk recurses into itself.
#[derive(Debug, Default)]
pub struct TsFieldMemo {
    /// A class's comment-stripped lines, by file, first line and last line, oldest first; at most
    /// `TS_CLASS_LINES_KEEP`. Keyed by the range: the lines depend on the file and the range alone, so every class
    /// of a one-line minified file shares one entry.
    pub class_lines: Mutex<VecDeque<((String, u32, u32), Arc<[String]>)>>,
    /// The declaration a class's body gives a field, by class id and field, read with no other pair being read.
    pub declarations: Mutex<HashMap<(String, String), Option<TsFieldLine>>>,
    /// The class a name stands for in a file, by file, language and name, for a file that is not Python.
    pub named_classes: Mutex<HashMap<(String, Language, String), Option<Node>>>,
    /// How many `ts_named_class` answers were worked out without the memo (a Python file's): a declaration worked out
    /// while this moved may hold one, so it is not stored.
    pub position_probes: AtomicU64,
}

impl TsFieldMemo {
    /// Forget every class's lines, field declaration and named class kept so far (the graph or the files changed).
    /// `position_probes` is left: only whether it moves during one read matters, never its value.
    pub fn clear(&self) {
        self.class_lines.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.declarations.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.named_classes.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }
}
