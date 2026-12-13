//! `owner_of`: the last name of the type a node is declared on.

use shared_model::Node;

/// The last name of the type `n` is declared on (`ChartViewBase` for `ChartViewBase::reset`, `Inner` for
/// `Outer::Inner::f`), or `None` for a top-level node.
pub(crate) fn owner_of(n: &Node) -> Option<&str> {
    let (path, _) = n
        .qualified_name
        .rsplit_once("::")
        .filter(|(p, _)| !p.is_empty())?;
    path.rsplit(['.', ':']).next()
}
