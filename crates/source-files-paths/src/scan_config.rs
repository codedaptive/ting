//! `ScanConfig`: the project settings discovery takes.

use std::collections::HashMap;

use ::shared::Language;

/// The parts of a project's `ccting.json` discovery reads, passed in by the caller (loading the file is not
/// discovery's job), and the index folder to skip. By default the four `ccting.json` settings are empty and the
/// folder is the one this process's `CCTING_DIR` sets. Patterns are gitignore syntax, matched case-insensitively
/// against root-relative paths, as the fork's matchers are.
#[derive(Debug, Clone, PartialEq)]
pub struct ScanConfig {
    /// `include`: first-party source forced into the index even when `.gitignore` drops it. Never a default-ignored
    /// folder, never past `exclude`.
    pub include: Vec<String>,
    /// `exclude`: paths kept out even when tracked, everywhere, embedded repos included. Wins over everything.
    pub exclude: Vec<String>,
    /// `includeIgnored`: gitignored folders whose embedded git repos are indexed all the same.
    pub include_ignored: Vec<String>,
    /// `extensions`: extra extension to language mappings (lowercase, with the dot), which also make a file a source.
    pub overrides: HashMap<String, Language>,
    /// The index folder's name, which the walk and the git listing skip (beside `.ccting`, `.ccting-*`, `.codegraph`
    /// and `.codegraph-*`). Defaults to this process's `CCTING_DIR` folder (`.ccting` when unset or not a plain
    /// name); a caller building for another folder (a CLI request's) sets it.
    pub index_folder: String,
}
