use super::FileSource;

pub(crate) enum RevisionPlace<'a> {
    Outside(&'a dyn FileSource),
    Held(&'a dyn FileSource, Vec<u8>),
    LeftOut(Vec<u8>),
}
