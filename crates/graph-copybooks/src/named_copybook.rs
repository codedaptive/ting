//! `NamedCopybook`: one copybook member a query names, with what the index knows about it.

use ::shared_model::Node;

/// A copybook member and its source file(s) and include sites.
#[derive(Debug, Clone, PartialEq)]
pub struct NamedCopybook {
    /// The member as the query spelled it.
    pub member: String,
    /// The indexed copybook file(s) the member resolves to: a `.cpy` file, or any COBOL file an include resolved
    /// to. Empty when the member's source is not indexed (a DB2 DCLGEN member, SQLCA, DFHAID).
    pub files: Vec<Node>,
    /// Every `COPY` / `EXEC SQL INCLUDE` statement naming the member, in file/line order, at most
    /// `MAX_COPYBOOK_INCLUDES`.
    pub includes: Vec<Node>,
}
