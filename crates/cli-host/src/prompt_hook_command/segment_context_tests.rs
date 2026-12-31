// codechi:test rit
use super::frontload::FrontloadPlan;
use super::segment_context::segment_context;
use ::shared::NodeKind;
use ::tool_support::project::SegmentMatch;
use std::path::{Path, PathBuf};

fn plan(via_sub_scan: bool, nudge_projects: Vec<PathBuf>) -> FrontloadPlan {
    FrontloadPlan { explore_root: Some("/work/api".into()), nudge_projects, via_sub_scan }
}

fn symbol(name: &str, kind: NodeKind, file_path: &str, start_line: u32) -> SegmentMatch {
    SegmentMatch { name: name.into(), kind, file_path: file_path.into(), start_line }
}

#[test]
fn zut_segment_medium_one_match_formats_plain_context() {
    let matches = [symbol("OrderStateMachine", NodeKind::Class, "orders.ts", 2)];
    assert_eq!(segment_context(&matches, &plan(false, vec![]), Path::new("/work/api")), concat!(
        "<ccting_context note=\"Ting found indexed symbols matching this prompt — query the graph before searching files.\">\n",
        "This project's Ting index contains symbols matching this request:\n",
        "  - OrderStateMachine (class — orders.ts:2)\n",
        "Call explore ONCE with the relevant names in one query (e.g. \"OrderStateMachine\") ",
        "to get their source, call paths, and blast radius — cheaper and more complete than Read/Grep.\n",
        "</ccting_context>\n",
    ));
}

#[test]
fn zut_segment_medium_lists_every_match_but_examples_only_first_three() {
    let matches = [
        symbol("OrderStateMachine", NodeKind::Class, "orders.ts", 2),
        symbol("advanceOrder", NodeKind::Function, "advance.ts", 14),
        symbol("OrderStatus", NodeKind::Enum, "status.ts", 7),
        symbol("pending", NodeKind::EnumMember, "status.ts", 8),
    ];
    assert_eq!(segment_context(&matches, &plan(false, vec![]), Path::new("/work/api")), concat!(
        "<ccting_context note=\"Ting found indexed symbols matching this prompt — query the graph before searching files.\">\n",
        "This project's Ting index contains symbols matching this request:\n",
        "  - OrderStateMachine (class — orders.ts:2)\n",
        "  - advanceOrder (function — advance.ts:14)\n",
        "  - OrderStatus (enum — status.ts:7)\n",
        "  - pending (enum_member — status.ts:8)\n",
        "Call explore ONCE with the relevant names in one query (e.g. \"OrderStateMachine advanceOrder OrderStatus\") ",
        "to get their source, call paths, and blast radius — cheaper and more complete than Read/Grep.\n",
        "</ccting_context>\n",
    ));
}

#[test]
fn zut_segment_medium_subscan_names_root_and_other_projects() {
    let matches = [symbol("OrderStateMachine", NodeKind::Class, "orders.ts", 2)];
    assert_eq!(segment_context(&matches, &plan(true, vec!["/work/web".into()]), Path::new("/work/api")), concat!(
        "<ccting_context note=\"Ting found indexed symbols matching this prompt — query the graph before searching files.\">\n",
        "This project's Ting index contains symbols matching this request:\n",
        "  - OrderStateMachine (class — orders.ts:2)\n",
        "Call explore ONCE with projectPath: \"/work/api\" with the relevant names in one query (e.g. \"OrderStateMachine\") ",
        "to get their source, call paths, and blast radius — cheaper and more complete than Read/Grep.\n",
        "\nOther indexed projects in this workspace — pass projectPath to query them:\n",
        "  - projectPath: \"/work/web\"\n",
        "</ccting_context>\n",
    ));
}
