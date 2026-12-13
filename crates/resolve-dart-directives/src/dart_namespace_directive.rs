//! `DartNamespaceDirective`: one `import` or `export` directive.

use crate::name_filter::NameFilter;

/// An `import` or `export` directive (fork `DartNamespaceDirective`, `dart-libraries.ts:60-66`).
#[derive(Debug, Clone, PartialEq)]
pub struct DartNamespaceDirective {
    /// The URI, then each conditional alternative (`if (dart.library.io) 'io.dart'`).
    pub uris: Vec<String>,
    /// The `p` of `import '…' as p`.
    pub prefix: Option<String>,
    /// What its `show` / `hide` combinators let through.
    pub filter: NameFilter,
}
