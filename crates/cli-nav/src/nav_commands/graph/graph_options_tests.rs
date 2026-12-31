// codechi:test zut
//! The fork's declarations (`codegraph.ts:2431-2434`, `2567-2570`), without `--fresh`/`--checkpoint`, which the
//! work order leaves out.

use super::graph_options;

#[test]
fn callers_and_callees_take_path_file_limit_and_json() {
    for command in ["callers", "callees"] {
        assert_eq!(
            graph_options(command),
            ["-p, --path <path>", "-f, --file <path>", "-l, --limit <number>", "-j, --json"],
            "{command}"
        );
    }
}

#[test]
fn impact_takes_a_depth_instead_of_a_limit() {
    assert_eq!(
        graph_options("impact"),
        ["-p, --path <path>", "-f, --file <path>", "-d, --depth <number>", "-j, --json"]
    );
}
