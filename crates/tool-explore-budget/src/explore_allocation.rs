//! Ranked source reservations and the files explicitly withheld to pointers.
#[derive(Default)]
pub struct ExploreAllocation {
    pub allowances: Vec<(String, usize)>,
    pub cliffed: Vec<String>,
    pub cliff_at: f64,
    pub pool: usize,
}
