//! `PascalMemo`: everything the Pascal scope rules read, kept for one resolver run.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use shared_model::Node;

use crate::file_outline::FileOutline;
use crate::routine_header::RoutineHeader;
use crate::scope_found::ScopeFound;

/// Answers kept by key: a file path, a node id, or a key the lookup builds from both and a lowercased name.
type Memo<T> = RefCell<HashMap<String, T>>;

/// The Pascal scope rules' memos for one `ResolutionContext` (the fork's `Memos`, pascal-scope.ts:622-665, plus
/// `declaredSupertypes`' memo, name-matcher.ts:23120-23131). The name index, the routine names, the generic types
/// and the project's files are read once; every other field keeps one lookup's answers by its key. `clear` empties
/// them all after the files change.
#[derive(Default)]
pub struct PascalMemo {
    pub names: OnceCell<HashMap<String, Vec<Node>>>,
    pub routine_names: OnceCell<HashSet<String>>,
    pub generic_types: OnceCell<HashMap<String, Vec<Node>>>,
    pub project_files: OnceCell<HashMap<String, Vec<String>>>,
    pub source_files: OnceCell<Vec<String>>,
    pub in_scope: Memo<Option<ScopeFound>>,
    pub nested_in_scope: Memo<Option<ScopeFound>>,
    pub routine_nodes: Memo<Option<Node>>,
    pub routine_qns: Memo<bool>,
    pub class_of_routine: Memo<Option<Node>>,
    pub class_by_qn: Memo<Option<Node>>,
    pub class_by_name: Memo<Option<Node>>,
    pub hierarchy: Memo<Option<Node>>,
    pub member_types: Memo<Option<Node>>,
    pub ancestors: Memo<Rc<[Node]>>,
    pub supertypes: Memo<Rc<[String]>>,
    pub used_files: Memo<Rc<[String]>>,
    pub own_files: Memo<Rc<[String]>>,
    pub unit_file_sets: Memo<Rc<[String]>>,
    pub includes: Memo<Rc<[String]>>,
    pub includers: Memo<Option<String>>,
    pub unit_files: Memo<Option<String>>,
    pub keywords: Memo<Option<&'static str>>,
    pub procedural: Memo<bool>,
    pub headers: Memo<Rc<[RoutineHeader]>>,
    pub outlines: Memo<Rc<FileOutline>>,
}
