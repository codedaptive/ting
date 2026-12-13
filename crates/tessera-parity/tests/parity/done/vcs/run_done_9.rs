//! Done 9's Rust step (one VCS library): bin/done-9.sh runs it once as
//! `ccjin run --live tessera-parity-done-9` (jin.toml) on the git trace its shim wrote.
//!
//! Ignored so the plain test run never needs a drive's trace. The source is `PARITY_DONE_9_SOURCE`, required: the
//! judged commit's tree, which bin/done-9.sh extracts. Every *.rs and Cargo.toml under its crates/ (skipping
//! `target` and hidden folders, the index folders `.ccting` and `.codegraph` among them) is searched for sites
//! (find_sites_in_text) and judged against done/vcs/site_classes.tsv (9a). The trace is `PARITY_DONE_9_TRACE` (9b1,
//! 9b2); 9b takes crates/vcs's production git spawn sites from the same scan. It prints the four lists it does not
//! judge, then render_assertions("done-9"), writes the same text to `PARITY_DONE_9_VERDICT` when that is set, and its
//! last line is the summary `done-9: judged 3 assertions, <f> failed`, the line the script takes as proof the step
//! ran. It panics on an input error before the summary; after writing and printing, it fails when any assertion
//! FAILed.

#[cfg(test)]
pub(crate) mod entry {
    use std::fs;
    use std::path::{Path, PathBuf};

    use crate::done::{fail_judged, render_assertions};
    use crate::done::vcs::{find_sites_in_text, judge_git_calls, judge_sites, read_git_trace, read_site_classes, Site};

    /// Every *.rs and Cargo.toml file under `dir`, recursively, skipping `target` and hidden folders (the index
    /// folders `.ccting` and `.codegraph` among them).
    fn source_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        for entry in entries {
            let entry = entry.unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry.file_type().unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            if kind.is_dir() {
                if !(name == "target" || name.starts_with('.')) {
                    source_files(&path, out);
                }
            } else if kind.is_file() && (name.ends_with(".rs") || name == "Cargo.toml") {
                out.push(path);
            }
        }
    }

    /// The sites of every source file under `root`/crates, with repo-relative paths, in path order.
    fn source_sites(root: &Path) -> Vec<Site> {
        let mut files = Vec::new();
        source_files(&root.join("crates"), &mut files);
        files.sort();
        files
            .iter()
            .flat_map(|file| {
                // Lossy: a test fixture need not be UTF-8, and a site's text is only reported.
                let bytes = fs::read(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
                let rel = file.strip_prefix(root).unwrap_or(file).to_string_lossy().into_owned();
                find_sites_in_text(&rel, &String::from_utf8_lossy(&bytes))
            })
            .collect()
    }

    /// `header`, then each line indented, or `  (none)`.
    fn list(header: &str, lines: &[String]) -> String {
        let mut text = format!("{header}\n");
        if lines.is_empty() {
            text.push_str("  (none)\n");
        }
        for line in lines {
            text.push_str(&format!("  {line}\n"));
        }
        text
    }

    harness_step!(harness_done_9,
        "a harness step: bin/done-9.sh runs it once");

    fn drive_step() {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = PathBuf::from(std::env::var("PARITY_DONE_9_SOURCE").expect(
            "PARITY_DONE_9_SOURCE is not set: it names the judged commit's tree, which bin/done-9.sh extracts",
        ));
        let classes_path = manifest.join("tests/parity/done/vcs/site_classes.tsv");
        let classes_text =
            fs::read_to_string(&classes_path).unwrap_or_else(|e| panic!("{}: {e}", classes_path.display()));
        let classes = read_site_classes(&classes_text).unwrap_or_else(|e| panic!("{}: {e}", classes_path.display()));
        let scanned = source_sites(&root);
        let sites = judge_sites(&scanned, &classes);
        let trace_path = std::env::var("PARITY_DONE_9_TRACE")
            .expect("PARITY_DONE_9_TRACE is not set: it names the git trace done-9.sh's shim wrote");
        let trace = fs::read_to_string(&trace_path).unwrap_or_else(|e| panic!("{trace_path}: {e}"));
        let mut assertions = vec![sites.assertion];
        assertions.extend(judge_git_calls(&read_git_trace(&trace), &scanned));
        let verdict = [
            list("done-9 name filters (not judged):", &sites.name_filters),
            list("done-9 stale class rows (not judged):", &sites.stale),
            list("done-9 test code (not judged):", &sites.tests),
            list("done-9 build scripts (not judged):", &sites.builds),
            render_assertions("done-9", &assertions),
        ]
        .concat();
        print!("{verdict}");
        if let Ok(path) = std::env::var("PARITY_DONE_9_VERDICT") {
            fs::write(&path, &verdict).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        fail_judged("done-9", assertions.iter().filter(|assertion| !assertion.pass).count());
    }
}
