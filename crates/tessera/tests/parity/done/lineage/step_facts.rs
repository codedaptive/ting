#[derive(Debug, Clone, Copy)]
pub struct StepFacts<'a> {
    pub ting_root: &'a str,
    pub expected_root: &'a str,
    pub watch: &'a str,
    pub levels: usize,
    pub edited_file: &'a str,
    pub at_once_status: &'a str,
    pub fresh_answer: &'a str,
}
