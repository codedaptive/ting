//! `CMacroRenameMemo`: the names C and C++ macros rename, read once for one resolver.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// The rename index (the fork's per-context `MEMO`, c-macro-renames.ts:22-31): `headers`, each macro name with the
/// headers that rename it, from one pass on the first ask; `sources`, each source file's own renamed names, read when
/// a name in it is first asked about; `answers`, what `rename` found for each file and name, before the line is
/// checked. A source file's names stay its own, where the fork adds them to one index, so an answer never depends on
/// which file was asked about first. A resolver owns one; `clear` drops it, as the fork's `clearCMacroRenames`
/// (:33-35) does.
#[derive(Default)]
pub struct CMacroRenameMemo {
    pub headers: RefCell<Option<HashMap<String, Vec<String>>>>,
    pub sources: RefCell<HashMap<String, HashSet<String>>>,
    pub answers: RefCell<HashMap<(String, String), Option<String>>>,
}
