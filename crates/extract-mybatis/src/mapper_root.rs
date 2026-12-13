//! `MapperRoot`: the root element of a MyBatis or iBatis mapper file.

/// What the fork's `findMapperRoot` returns: the namespace (empty for a namespace-less iBatis `<sqlMap>`), the
/// dialect, and the offsets (UTF-16 units) of the root's body, from just past its opening tag to its closing tag or
/// the end of the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MapperRoot {
    /// The `namespace` attribute's value.
    pub namespace: String,
    /// True for an iBatis 2 `<sqlMap>`, which adds the `<statement>` and `<procedure>` verbs; false for a
    /// MyBatis 3 `<mapper>`.
    pub ibatis: bool,
    /// Offset just past the opening tag.
    pub body_start: usize,
    /// Offset of the closing tag, or the text's length when there is none.
    pub body_end: usize,
}
