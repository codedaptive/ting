//! Match built-in and project rules supplied as text.

mod build_output_folder_under_src;
mod default_ignore;
mod default_ignore_ignores;
mod default_ignore_patterns;
mod defaults_only_ignore;
mod jvm_build_package_dirs;
mod optional_rules;

pub use default_ignore::DefaultIgnore;
pub use defaults_only_ignore::defaults_only_ignore;
pub use optional_rules::optional_rules;

impl DefaultIgnore {
    /// Apply root ignore rules after the built-in defaults.
    pub fn from_patterns(project: &[String]) -> Self {
        let mut all = default_ignore_patterns::default_ignore_patterns();
        all.extend_from_slice(project);
        Self {
            rules: shared_files::GitignoreRules::from_lines(&all),
            project_rules: optional_rules(project),
        }
    }
}

/// Decode ignore lines, rejecting binary or invalid UTF-8 files as a whole.
pub fn ignore_lines(bytes: &[u8]) -> Vec<String> {
    if bytes.contains(&0) {
        return Vec::new();
    }
    std::str::from_utf8(bytes)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}
