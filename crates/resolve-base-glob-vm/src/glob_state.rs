#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GlobState {
    pub position: usize,
    pub captures: Vec<Option<(usize, usize)>>,
}
