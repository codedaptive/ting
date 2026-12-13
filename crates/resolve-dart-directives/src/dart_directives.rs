//! `DartDirectives`: the directives at the head of a Dart file.

use crate::dart_namespace_directive::DartNamespaceDirective;
use crate::dart_part_of::DartPartOf;

/// The `library`, `part`, `part of`, `import` and `export` directives at the head of a Dart file (fork
/// `DartDirectives`, `dart-libraries.ts:69-76`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct DartDirectives {
    /// `library a.b;` gives `a.b`, `library;` gives an empty name, no directive `None`.
    pub library_name: Option<String>,
    pub part_of: Option<DartPartOf>,
    /// The URIs of its `part` directives.
    pub parts: Vec<String>,
    pub imports: Vec<DartNamespaceDirective>,
    pub exports: Vec<DartNamespaceDirective>,
}
