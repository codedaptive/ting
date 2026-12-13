//! `test_suite_section`: the markdown report's collapsed list of test suites that reference the diff.

use super::plural::plural;
use tool_blast_radius::Module;
use std::collections::BTreeSet;

/// Test suite files listed in the collapsed test-suite section before a "…N more" line.
const MAX_TEST_FILES_LISTED: usize = 20;

/// The collapsed test-suite section of the fork's `detailSections` (render.ts:202-215): how many test files of
/// `test_modules` reference the diff and how many symbols they hold, then the files, sorted, up to
/// MAX_TEST_FILES_LISTED.
pub(crate) fn test_suite_section(test_modules: &[Module]) -> Vec<String> {
    let symbols: usize = test_modules.iter().map(|m| m.symbols.len()).sum();
    let files: BTreeSet<&String> = test_modules.iter().flat_map(|m| &m.files).collect();
    let verb = if files.len() == 1 {
        "references"
    } else {
        "reference"
    };
    let mut out = vec![
        "<details>".to_string(),
        format!("<summary>{} also {verb} this code</summary>", plural(files.len(), "test suite")),
        String::new(),
        // Names only the table: this report draws no diagram.
        format!(
            "{}, kept out of the table so they cannot crowd out the areas a reviewer has to look at.",
            plural(symbols, "symbol")
        ),
        String::new(),
    ];
    out.extend(
        files
            .iter()
            .take(MAX_TEST_FILES_LISTED)
            .map(|f| format!("- `{f}`")),
    );
    if files.len() > MAX_TEST_FILES_LISTED {
        out.push(format!("- …{} more", files.len() - MAX_TEST_FILES_LISTED));
    }
    out.push(String::new());
    out.push("</details>".to_string());
    out
}
