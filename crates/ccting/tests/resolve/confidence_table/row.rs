//! `Row`: one method and case of the confidence table.

/// One method and case of the table.
pub struct Row<'a> {
    /// The method's label in the table (`Import`, `QN`, `IM`, ...); `check` compares `by`, not this.
    pub method: &'a str,
    pub case: &'a str,
    /// The fork's confidence for the case.
    pub value: f64,
    /// The fork's `resolvedBy` text for the case (`import`, `qualified-name`, ...).
    pub by: &'a str,
    /// The fork's line, `NM:25161` style.
    pub fork: &'a str,
    /// The Rust line that writes the value, `r/name_match/...rs:48` style.
    pub rust: &'a str,
    /// The project: (path, content).
    pub files: &'a [(&'a str, &'a str)],
    /// The file the reference is written in.
    pub from: &'a str,
    /// The target's qualified name, or for a file target its path.
    pub target: &'a str,
    /// Whether the run asks the `JsImportResolver` first.
    pub imports: bool,
}
