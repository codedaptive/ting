use store::EdgeKey;

#[derive(Debug, Default, PartialEq)]
pub struct KeyMoves {
    pub moved_hidden: Vec<(EdgeKey, EdgeKey)>,
    pub dropped_overrides: Vec<EdgeKey>,
    pub moved_held: Vec<(EdgeKey, EdgeKey)>,
    pub back_to_reference: Vec<EdgeKey>,
}
