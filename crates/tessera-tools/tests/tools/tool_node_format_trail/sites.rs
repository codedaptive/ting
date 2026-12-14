use super::*;

pub(super) fn rit_caller_shows_both_call_site_lines_once() {
    let nodes = [
        symbol("log", NodeKind::Method, "log", "src/report.ts", 2),
        symbol("build", NodeKind::Method, "build", "src/report.ts", 8),
    ];
    let mut first = edge("build", "log", EdgeKind::Calls, None);
    first.line = Some(9);
    let mut second = edge("build", "log", EdgeKind::Calls, None);
    second.line = Some(10);
    let project = graph_project("trail-sites", &nodes, &[first, second]);
    let text = format_trail(&project.open(), &nodes[0]);
    assert_eq!(text.lines().last().unwrap(), "**Called by ←** build (src/report.ts:9, 10)");
}

pub(super) fn rit_busy_caller_shows_three_sites_and_the_remainder() {
    let nodes = [
        symbol("log", NodeKind::Method, "log", "src/report.ts", 2),
        symbol("busy", NodeKind::Function, "busy", "src/busy.ts", 3),
    ];
    let edges: Vec<_> = (4..=33)
        .map(|line| {
            let mut call = edge("busy", "log", EdgeKind::Calls, None);
            call.line = Some(line);
            call
        })
        .collect();
    let project = graph_project("trail-busy", &nodes, &edges);
    let text = format_trail(&project.open(), &nodes[0]);
    assert_eq!(text.lines().last().unwrap(), "**Called by ←** busy (src/busy.ts:4, 5, 6, +27 more)");
}

pub(super) fn rit_caller_without_a_site_falls_back_to_its_declaration() {
    let nodes = [
        symbol("log", NodeKind::Method, "log", "src/report.ts", 2),
        symbol("build", NodeKind::Method, "build", "src/report.ts", 8),
    ];
    let project = graph_project("trail-no-site", &nodes, &[edge("build", "log", EdgeKind::Calls, None)]);
    let text = format_trail(&project.open(), &nodes[0]);
    assert_eq!(text.lines().last().unwrap(), "**Called by ←** build (src/report.ts:8)");
}

pub(super) fn rit_recursion_is_a_caller_once_and_never_a_callee() {
    let nodes = [
        symbol("factorial", NodeKind::Function, "factorial", "src/math.ts", 1),
        symbol("tally", NodeKind::Function, "tally", "src/math.ts", 5),
        symbol("multiply", NodeKind::Function, "multiply", "src/math.ts", 10),
    ];
    let mut recursive = edge("factorial", "factorial", EdgeKind::Calls, None);
    recursive.line = Some(2);
    let mut tally = edge("tally", "factorial", EdgeKind::Calls, None);
    tally.line = Some(6);
    let project = graph_project(
        "trail-recursive",
        &nodes,
        &[recursive, tally, edge("factorial", "multiply", EdgeKind::Calls, None)],
    );
    let text = format_trail(&project.open(), &nodes[0]);
    let calls = text.lines().find(|line| line.starts_with("**Calls →**")).unwrap();
    assert_eq!(calls, "**Calls →** multiply (src/math.ts:10)");
    let callers = text.lines().find(|line| line.starts_with("**Called by ←**")).unwrap();
    assert_eq!(callers, "**Called by ←** factorial (src/math.ts:2, calls itself), tally (src/math.ts:6)");
}
