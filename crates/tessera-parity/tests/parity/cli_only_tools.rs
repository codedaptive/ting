//! The CLI-only row tools: the first column of `cli_only.tsv`, compiled in. `tool/tessera_args.mjs` reads the
//! same file to route these rows to Tessera's CLI, so the router and the comparer share one list.
use std::collections::BTreeSet;

pub fn cli_only_tools() -> BTreeSet<String> {
    include_str!("cli_only.tsv")
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
        .filter_map(|line| line.split('\t').next())
        .map(str::to_owned)
        .collect()
}
