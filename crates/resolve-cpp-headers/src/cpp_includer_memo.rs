//! `CppIncluderMemo`: which files include a C or C++ file, read once for one resolver.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use shared_model::Node;

/// The includer index (fork `cpp-includers.ts` `Memo`, :33-42): `by_name`, every C and C++ `#include` (its import
/// node) by the file name it spells (`a/b.h` → `b.h`), read on the first ask; `targets`, the indexed file each import
/// node's `#include` names (`None`: none), resolved on its first ask; `includers`, each asked file's includers. A
/// resolver owns one; `clear` drops it, as the fork's `clearCppIncluderMemos` (:46-48) does.
#[derive(Default)]
pub struct CppIncluderMemo {
    pub by_name: RefCell<Option<Rc<HashMap<String, Vec<Node>>>>>,
    pub targets: RefCell<HashMap<String, Option<String>>>,
    pub includers: RefCell<HashMap<String, Rc<HashSet<String>>>>,
}
