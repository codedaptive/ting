//! `CppTemplateMemo`: the template parameters around each C or C++ declaration, read once for one resolver.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// `template_parameters_around` of each declaration, by node id (the fork's per-context `TEMPLATE_PARAMETERS`,
/// cpp-type-aliases.ts:393). A resolver owns one; `clear` drops it, as the fork's `clearCppTypeAliasMemos`
/// (:396-401) drops `TEMPLATE_PARAMETERS`.
#[derive(Default)]
pub struct CppTemplateMemo {
    pub by_node: RefCell<HashMap<String, Rc<HashSet<String>>>>,
}
