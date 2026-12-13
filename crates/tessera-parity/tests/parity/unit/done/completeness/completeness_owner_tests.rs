use crate::done::completeness::{completeness_owner, read_done_answer};

fn zut_completeness_owner() {
    for (row, json, expected) in [
        ("call\tcallers/q\tcallers\t{}", false, "tools crates/tool-support/src/handlers/one_state_text_with_folder.rs:54"),
        ("call\timpact/q\timpact\t{}", true, "tools crates/tool-support/src/handlers/one_state_json_with_folder.rs:46"),
        ("cli\tcallers/q\tcallers\tq", false, "server crates/cli-nav/src/nav_commands/graph/state_member_lines.rs:38"),
        ("cli\timpact/q\timpact\tq\t-j", true, "server crates/cli-nav/src/nav_commands/graph/state_members.rs:17"),
        ("cli\torphans/q\torphans\t-b\tx", false, "tools crates/tool-orphans/src/render/text_report.rs:49"),
        ("call\torphans/q\torphans\t{}", true, "tools crates/tool-orphans/src/render/json_report.rs:32"),
        ("cli\taffected/q\taffected\tf\t-q", false, "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:110"),
        ("cli\taffected/q\taffected\tf\t-j", true, "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:79"),
    ] {
        let answer = read_done_answer(row, "--- exit 0 ---\n").unwrap();
        assert_eq!(completeness_owner(&answer, json), expected, "{row}");
    }
}

case_table! {
    zut_completeness_owner,
}
