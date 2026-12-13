//! `ModuleConfigEntries`: a module-config snapshot's files and what was read from each.

use std::collections::BTreeMap;

/// Project-relative config path to its entry: the digest of what resolution reads from it (`config_file_digest`),
/// or `absent` for a file not there (fork 4fdda779 src/resolution/index.ts:258-264). The entries this crate writes
/// carry no `@<stamp>` suffix: `ResolutionContext` has no stat, so they take the fork's older digest-only form, which
/// `changed_module_configs` compares the same way.
pub type ModuleConfigEntries = BTreeMap<String, String>;
