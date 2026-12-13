//! `PackageEntries`: what a package.json declares its importers reach.

use std::collections::BTreeMap;

/// What a package.json declares a package's importers reach, as project-relative targets, best candidate first. A
/// target may name build output the index does not hold; the resolver then reads the source it is built from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PackageEntries {
    /// The `exports` map in file order: `.`, `./utils`, `./schema/*` to targets. A string, an array or a
    /// conditions-only `exports` is the `.` entry; a key mapped to `null` holds no target.
    pub exports: Option<Vec<(String, Vec<String>)>>,
    /// The package root's `source`, `module`, `main`, `types` and `typings` fields, read after `exports`.
    pub main: Option<Vec<String>>,
}

/// Where an import of a workspace or path-dependency package lands, before any file is probed.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceImportTargets {
    /// The entries the package declares for the import, best first: what `exports` names for it in condition order,
    /// then, for the package root, its `main`-style fields.
    pub declared: Vec<String>,
    /// The package's directory plus the import's subpath (`packages/ui/widgets`), extension-less.
    pub directory: String,
    /// The package's directory.
    pub package_dir: String,
}

/// Workspace member packages, ohpm `file:` dependencies and path dependencies (fork `WorkspacePackages`); every path
/// is project-relative and `/`-separated.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorkspacePackages {
    /// Package name to its directory: the workspace members, ohpm's `file:` dependencies and the root package.json's
    /// path dependencies. The first declaration of a name wins.
    pub by_name: BTreeMap<String, String>,
    /// Member name to its declared entry file, when the member's `oh-package.json5` names one (`"main"`).
    pub entry_by_name: BTreeMap<String, String>,
    /// The entries an npm-style package's package.json declares, by the package's directory.
    pub entries_by_dir: BTreeMap<String, PackageEntries>,
    /// The path dependencies a package.json below the root declares: its directory, then dependency name to target
    /// directory. Seen only from the files under that manifest.
    pub scoped_by_name: BTreeMap<String, BTreeMap<String, String>>,
}
