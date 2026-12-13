//! `CppMacroMemo`: what the preprocessor walk of a C or C++ translation unit has read, for one resolver.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::macro_directive_event::MacroDirectiveEvent;
use crate::macro_timeline::MacroTimeline;
use shared_model::Language;

/// The walk's caches (fork cpp-macro-visibility.ts `Cache`, :40-49): `summaries`, each file's directives;
/// `includes`, each include's target per language, including file, quoting and spec; `by_basename`, the indexed files
/// by basename, built on the first include no other rule explains; `watched`, one timeline per language, root file and
/// macro name. A resolver owns one; `clear` drops it, as the fork's `clearCppMacroVisibility` (:63-65) does.
#[derive(Default)]
pub struct CppMacroMemo {
    pub(crate) summaries: RefCell<HashMap<String, Rc<Vec<MacroDirectiveEvent>>>>,
    pub(crate) includes: RefCell<HashMap<(Language, String, bool, String), Option<String>>>,
    pub(crate) by_basename: RefCell<Option<HashMap<String, Vec<String>>>>,
    pub(crate) watched: RefCell<HashMap<(Language, String, String), MacroTimeline>>,
}
