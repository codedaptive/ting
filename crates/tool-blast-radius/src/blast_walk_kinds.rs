//! `BLAST_WALK_KINDS`: the edge kinds the blast walk follows.

/// Incoming dependency edge kinds the walk follows: `calls`, `references`, `imports`, `implements`, `extends`,
/// `instantiates` and `decorates`. The last two are dependencies where the dependent can break when the target
/// changes. It does not follow `contains` or `exports`: a file contains or exports everything in it, so walking
/// either reports the whole file. It also excludes `type_of`, `returns`, `overrides` and `navigates` to limit the
/// walk's reach.
pub const BLAST_WALK_KINDS: &[&str] = &[
    "calls",
    "references",
    "imports",
    "implements",
    "extends",
    "instantiates",
    "decorates",
];
