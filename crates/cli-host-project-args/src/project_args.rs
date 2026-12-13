//! `ProjectArgs`: what the `project` command's arguments ask for.

use ::builder::registry::ProjectKind;

/// The parsed `project` command line. `Help` and `Fail` carry the whole text to print: help on stdout with exit 0,
/// a failure on stderr with exit 1. The path of `Seed`, `Pin`, `Unpin` and `Remove`, and the folder and base of
/// `Register`, are as given; `Register`'s kind is `Overlay` unless `--kind index` was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectArgs {
    List { json: bool },
    Seed(String),
    Register { folder: String, base: String, kind: ProjectKind },
    Pin(String),
    Unpin(String),
    Remove(String),
    Help(String),
    Fail(String),
}
