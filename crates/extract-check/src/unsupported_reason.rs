//! The `UnsupportedReason` enum: why a file gets no parse check.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

/// Why a file gets no parse check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsupportedReason {
    /// The indexer reads the file through a route of its own rather than one grammar's tree: a Svelte, Vue, Astro
    /// or Razor component, a Liquid template, MyBatis XML, a Delphi form, or tag-based CFML or CFScript.
    SeveralTrees,
    /// The indexer parses no tree for the file's language.
    NotParsed,
}
