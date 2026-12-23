use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

pub(crate) struct OldFileView<'a> {
    pub(crate) inner: &'a dyn ResolutionContext,
    pub(crate) path: &'a str,
    pub(crate) before: &'a [Node],
    pub(crate) text: Option<&'a str>,
}
