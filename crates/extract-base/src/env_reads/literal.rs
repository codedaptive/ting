use std::borrow::Cow;

pub(crate) struct Literal<'a> {
    pub(crate) close: Cow<'a, [u8]>,
    pub(crate) width: usize,
    pub(crate) multiline: bool,
    pub(crate) escape: Cow<'a, [u8]>,
    pub(crate) interpolation: Option<Cow<'a, [u8]>>,
}
