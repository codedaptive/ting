//! Turns a folder of raw answers into a folder of goldens.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::normalise_text::normalise_text;

/// Writes every `.txt` file under `raw` to the same relative path under `out`, normalised with `literals`, and
/// removes each `.txt` file under `out` that `raw` does not have (an answer dropped from the query set must not
/// linger as a golden). Files in `out` that are not `.txt` (a README) are left alone. Returns how many answers it
/// wrote. A missing `raw` folder is an error.
pub fn normalise_answer_dir(
    raw: &Path,
    out: &Path,
    literals: &[(String, String)],
) -> io::Result<usize> {
    let wanted = txt_files(raw, raw)?;
    for rel in &wanted {
        let text = fs::read_to_string(raw.join(rel))?;
        let dest = out.join(rel);
        fs::create_dir_all(dest.parent().unwrap_or(out))?;
        fs::write(dest, normalise_text(&text, literals))?;
    }
    if out.exists() {
        for rel in txt_files(out, out)? {
            if !wanted.contains(&rel) {
                fs::remove_file(out.join(rel))?;
            }
        }
    }
    Ok(wanted.len())
}

/// The `.txt` files under `dir`, as paths relative to `base`, sorted.
fn txt_files(dir: &Path, base: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(txt_files(&path, base)?);
        } else if path.extension().is_some_and(|e| e == "txt") {
            found.push(path.strip_prefix(base).unwrap_or(&path).to_path_buf());
        }
    }
    found.sort();
    Ok(found)
}
