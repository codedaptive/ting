//! Actual probe inputs and outcomes, retained independently of derived exit events.
#[derive(Clone, Debug, PartialEq)]
pub struct GuardProbeFact {
    pub pgid: u32,
    pub source: &'static str,
    pub returned: Option<i32>,
    pub errno: Option<i32>,
    pub absent: Result<bool, String>,
}
