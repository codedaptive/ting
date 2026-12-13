//! `CppUsingMemo`: each C or C++ file's `using`s and the project's namespace aliases, read once for one resolver.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use resolve_cpp_syntax::CppUsing;

/// `cpp_usings_in` of each file, by path (the fork's per-context `USINGS`, cpp-supertypes.ts:466), and the project's
/// `cpp_namespace_aliases` once read (`CPP_NS_ALIASES`, cpp-namespaces.ts:22). A resolver owns one; `clear` drops
/// both, as the fork's `clearCppSupertypeMemos` (cpp-supertypes.ts:469-473) drops `USINGS` and
/// `clearCppNamespaceMemos` (cpp-namespaces.ts:156-160) drops `CPP_NS_ALIASES`.
#[derive(Default)]
pub struct CppUsingMemo {
    pub records: RefCell<HashMap<String, Rc<[CppUsing]>>>,
    pub namespace_aliases: RefCell<Option<Rc<HashMap<String, String>>>>,
}
