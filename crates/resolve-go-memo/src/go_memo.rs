//! `GoMemo`: everything the Go gate reads, kept for one resolver run.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use resolve_go_scope::GoScopes;
use crate::go_type_ref::GoTypeRef;
use crate::go_struct_members::GoStructMembers;
use crate::go_type_spec::GoTypeSpec;
use resolve_go_packages::GoPackages;
use crate::go_qualification::GoQualification;

/// The Go gate's memos for one `ResolutionContext`: package lookups, scope indexes, each reference's qualification
/// keyed by file, line, column and name (the fork keeps one map per context, `GO_QUALIFIERS`,
/// `src/resolution/name-matcher.ts:3089, 3100-3104`), and each file's `package` clause (`GO_PACKAGE_CLAUSES`,
/// `src/resolution/name-matcher.ts:26365`), each alias's target and each type's embeddings by node id
/// (`GO_ALIAS_TARGETS`, `GO_EMBEDS`, `src/resolution/name-matcher.ts:25945, 25990`), and the unread files of each
/// package with the methods their text declares (`GO_PACKAGE_FILES`, `GO_UNREAD_FILES`, `GO_UNREAD_METHODS`,
/// `src/resolution/name-matcher.ts:27040-27042`), and what the value reader reads once: each file's names bound from
/// a type assertion (`GO_ASSERTION_BINDINGS`, `src/resolution/name-matcher.ts:26134`), each type declaration's spec
/// and each struct's members by node id, each function's type parameters by node id (`GO_TYPE_SPECS`,
/// `GO_STRUCT_MEMBERS`, `GO_FUNC_TYPE_PARAMS`, `src/resolution/name-matcher.ts:26845-26847`), and whether a file
/// declares a generic function (the fork's `GoScopeIndex.generic`, `src/resolution/name-matcher.ts:27712`). `clear`
/// empties them all after the files change.
#[derive(Default)]
pub struct GoMemo {
    pub packages: GoPackages,
    pub scopes: GoScopes,
    pub qualifications: RefCell<HashMap<String, GoQualification>>,
    pub(crate) package_clauses: RefCell<HashMap<String, Option<Rc<str>>>>,
    pub alias_targets: RefCell<HashMap<String, Option<Option<GoTypeRef>>>>,
    pub embeds: RefCell<HashMap<String, Rc<Vec<GoTypeRef>>>>,
    /// The indexed non-test `.go` files by package directory, read once.
    pub package_files: OnceCell<HashMap<String, Vec<String>>>,
    pub unread_files: RefCell<HashMap<String, Rc<Vec<String>>>>,
    pub unread_methods: RefCell<HashMap<String, Option<Rc<HashSet<String>>>>>,
    pub assertion_bindings: RefCell<HashMap<String, Rc<HashSet<String>>>>,
    pub type_specs: RefCell<HashMap<String, Option<Rc<GoTypeSpec>>>>,
    pub struct_members: RefCell<HashMap<String, Option<Rc<GoStructMembers>>>>,
    pub func_type_params: RefCell<HashMap<String, Rc<HashMap<String, String>>>>,
    pub generic_files: RefCell<HashMap<String, bool>>,
}
