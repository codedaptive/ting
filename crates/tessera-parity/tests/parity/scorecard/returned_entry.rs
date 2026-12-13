//! One entry a tool's answer returned, with the rule-49 marks it carried.

/// What an answer showed for one symbol: its name, file and line, the confidence score shown with it (server spec
/// rule 49's `[low confidence <n>]` or JSON `confidence`; None when none was shown) and whether it was marked bound
/// by name only.
#[derive(Clone, Debug, PartialEq)]
pub struct ReturnedEntry {
    pub symbol: String,
    pub file: String,
    pub line: u32,
    pub confidence: Option<f64>,
    pub name_only: bool,
}
