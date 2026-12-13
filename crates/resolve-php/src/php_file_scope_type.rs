//! `PhpFileScope`: a PHP file's namespace and its `use` imports.

/// A PHP file's `namespace` (empty when it declares none) and its `use` imports, alias to fully qualified name, in
/// the order each alias was first imported; a later import of the same alias replaces the name in place, as the
/// fork's `Map` does.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct PhpFileScope {
    pub namespace: String,
    pub uses: Vec<(String, String)>,
}
