use std::collections::BTreeSet;

use crate::cli_only_tools::cli_only_tools;

fn zut_cli_only_tools_is_the_first_column_of_each_data_row() {
    let tools = cli_only_tools();
    let expected: BTreeSet<String> = ["cli-explore", "context", "affected", "implementations", "cycles"]
        .into_iter()
        .map(str::to_owned)
        .collect();

    assert_eq!(tools, expected);
    assert!(!tools.contains("explore"));
}

case_table! {
    zut_cli_only_tools_is_the_first_column_of_each_data_row,
}
