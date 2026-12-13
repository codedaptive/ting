//! Which code started a git call ccting made.

/// The code a git call is traced to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Attribution {
    /// crates/vcs's own git spawn, found by 9a's source scan: a question outside ccvcslib.
    CratesVcs,
    /// A git write, whoever asked it (server spec rule 19: the product reads version control and never writes it);
    /// carries the git subcommand.
    Write(String),
    /// ccvcslib, which spawns git by design; carries the git subcommand, one of the reads ccvcslib runs.
    Ccvcslib(String),
    /// Neither: no known code asks git this.
    Unattributed,
}
