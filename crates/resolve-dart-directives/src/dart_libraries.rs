//! `DartLibraries`: the memos of the Dart library model.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::dart_directives::DartDirectives;
use crate::file_scope::FileScope;
use crate::name_filter::NameFilter;
use crate::namespace::Namespace;
use crate::pub_package::PubPackage;

/// What the Dart library model has worked out so far, for one resolver (fork `Memo`, `dart-libraries.ts:358-372`,
/// with `FileScope`'s lazy parts as `imported` and `visible`). Paths are project-relative.
#[derive(Debug, Default)]
pub struct DartLibraries {
    /// Per file, its directives (`None`: unreadable).
    pub directives: HashMap<String, Option<Arc<DartDirectives>>>,
    /// Per directory, the package of the nearest pubspec.yaml at or above it.
    pub package_of_dir: HashMap<String, Option<PubPackage>>,
    /// By name, the packages holding an indexed .dart file (read on first use).
    pub packages: Option<HashMap<String, Vec<PubPackage>>>,
    /// By package root and dependency name, the directories its `path:` dependencies of that name point at.
    pub path_dependencies: HashMap<(String, String), Vec<String>>,
    /// By `library` name, the files declaring it (read on first use).
    pub library_names: Option<HashMap<String, Vec<String>>>,
    /// Per file, its library file (`None`: unknown).
    pub library_of: HashMap<String, Option<String>>,
    /// A part's parent: the file its `part of` names.
    pub parent_of: HashMap<String, String>,
    /// Per library, its files.
    pub members: HashMap<String, Arc<Vec<String>>>,
    /// Per library, what it exports.
    pub exports: HashMap<String, Arc<Namespace>>,
    /// Per file, its scope (`None`: unknown).
    pub scopes: HashMap<String, Option<Arc<FileScope>>>,
    /// Per file, by import prefix (empty for none), the libraries its imports name, each with the import's filter.
    pub imported: HashMap<String, Arc<HashMap<String, Vec<(NameFilter, String)>>>>,
    /// By file, prefix and declaring file, the filters through which that prefix's imports bring the names in.
    pub visible: HashMap<(String, String, String), Vec<NameFilter>>,
    /// Per file, the import prefixes its library's imports declare (`dart_import_prefixes`).
    pub prefixes: HashMap<String, Arc<HashSet<String>>>,
}
