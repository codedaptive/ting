//! `CppBaseMemo`: the bases of each C or C++ class, read once for one resolver.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// `bases` of each class, by qualified name (the fork's per-context `BASES`, cpp-type-aliases.ts:390). A resolver owns
/// one; `clear` drops it, as the fork's `clearCppTypeAliasMemos` (:396-401) drops `BASES`.
#[derive(Default)]
pub struct CppBaseMemo {
    pub by_class: RefCell<HashMap<String, Rc<[String]>>>,
}
