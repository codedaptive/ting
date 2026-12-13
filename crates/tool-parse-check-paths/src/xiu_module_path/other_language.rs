use shared::{FileRecord, Language};
use source_files::detect_language;
use tool_support::project::IndexedProject;
use server_core::projects::ProjectHandle;

/// Why `rel`, on disk when `on_disk`, is not a `language` file, in plain words: its `record` reads it as another
/// language, or it has no record and Tessera would index it (`indexed`) as another. None for a file not on disk, and
/// for one read as `language` or as no language Tessera indexes.
pub(super) fn other_language(
    project: &IndexedProject,
    rel: &str,
    language: &str,
    on_disk: bool,
    record: Option<&FileRecord>,
    indexed: bool,
) -> Option<String> {
    if !on_disk {
        return None;
    }
    match record {
        Some(record) => (record.language.as_str() != language)
            .then(|| format!("{rel} is indexed as {}, not {language}.", record.language)),
        None => {
            let detected = detect_language(rel, None, None, Some(project.root()));
            (indexed && detected != Language::Unknown && detected.as_str() != language)
                .then(|| format!("{rel} is a {detected} file, not {language}."))
        }
    }
}
