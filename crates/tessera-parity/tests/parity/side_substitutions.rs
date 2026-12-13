//! The substitutions the normaliser uses for one side's answers.
use std::fs;
use std::path::Path;

use crate::known_mappings::known_mappings;
use crate::output_text_strips::output_text_strips;
use crate::read_known_differences::read_known_differences;
use crate::read_substitutions::read_substitutions;

pub fn side_substitutions(subst_text: &str, side: &str) -> Result<Vec<(String, String)>, String> {
    let mut subs = read_substitutions(subst_text);
    if side == "tessera" {
        let list = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity/known-differences.tsv");
        let text = fs::read_to_string(&list).map_err(|e| format!("{}: {e}", list.display()))?;
        subs.extend(known_mappings(
            &read_known_differences(&text)?,
            env!("CARGO_PKG_VERSION"),
        ));
        subs.extend(output_text_strips());
    }
    Ok(subs)
}
