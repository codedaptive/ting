mod extract_markup_file;
mod extract_markup_file_with;
mod liquid_fixtures;
mod markup_fixtures;
mod sfc_fixtures;

use std::path::Path;

fn fixtures(root: &Path) -> Vec<String> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("fixture dir").map(|e| e.expect("entry").path()) {
            if entry.is_dir() {
                walk(&entry, base, out);
            } else {
                out.push(entry.strip_prefix(base).expect("under base").to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}
