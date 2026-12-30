#[derive(Debug)]
pub struct LineageRun {
    pub name: String,
    pub facts: Vec<(String, String)>,
    pub steps: Vec<(String, String, String)>,
    pub guidance: Vec<(String, String)>,
    pub ninth: Vec<(String, String)>,
    pub parent_moves: Vec<(String, String)>,
}
