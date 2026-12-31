use super::FileSource;

#[derive(Clone, Copy)]
pub struct HeldPaths<'a> {
    pub source: &'a dyn FileSource,
    pub is_held: &'a (dyn Fn(&str) -> bool + Sync),
}
