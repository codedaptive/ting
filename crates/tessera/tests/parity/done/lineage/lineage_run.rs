#[derive(Debug)]
pub struct LineageRun {
    pub name: String,
    pub facts: Vec<(String, String)>,
    pub steps: Vec<(String, String, String)>,
    pub guidance: Vec<(String, String)>,
    pub ninth: Vec<(String, String)>,
}
