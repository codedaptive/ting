// codechi:test rit
//! Sibling tests of `declaration_source_window` (fork `declarationSourceWindow`, swift-objc.ts 150 and 157–164): the
//! declaration's line and the three lines above it, joined by '\n'; nothing when the file cannot be read.

use super::declaration_source_window::declaration_source_window;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// Six numbered lines; the declaration a test asks about is on the line it names.
const SIX: &str = "l1\nl2\nl3\nl4\nl5\nl6\n";

fn declared_at(line: u32) -> Node {
    node(
        "method:Chart.swift:animate",
        NodeKind::Method,
        "animate",
        "Chart::animate",
        "Chart.swift",
        Language::Swift,
        line,
    )
}

fn window(content: Option<&str>, line: u32) -> String {
    let mut ctx = MemoryContext::default();
    if let Some(text) = content {
        ctx.add_file("Chart.swift", text);
    }
    declaration_source_window(&declared_at(line), &ctx)
}

#[test]
fn the_window_ends_at_the_declaration_line_and_holds_the_three_lines_above() {
    // swift-objc.ts 161–163: lines startLine-1-3 .. startLine (exclusive), so l2..l5 for a declaration on line 5.
    assert_eq!(window(Some(SIX), 5), "l2\nl3\nl4\nl5");
}

#[test]
fn the_fourth_line_above_and_the_line_below_are_outside_the_window() {
    let got = window(Some(SIX), 5);
    assert!(!got.contains("l1"), "{got:?}");
    assert!(!got.contains("l6"), "{got:?}");
}

#[test]
fn a_declaration_near_the_start_of_the_file_takes_the_lines_it_has() {
    // swift-objc.ts 161: `Math.max(0, …)` clamps the start.
    assert_eq!(window(Some(SIX), 1), "l1");
    assert_eq!(window(Some(SIX), 2), "l1\nl2");
}

#[test]
fn the_window_holds_an_attribute_three_lines_above_but_not_four() {
    let text = "@objc\nl2\nl3\nl4\nfunc animate() {}\n";
    assert_eq!(window(Some(text), 4), "@objc\nl2\nl3\nl4");
    assert_eq!(window(Some(text), 5), "l2\nl3\nl4\nfunc animate() {}");
}

#[test]
fn a_file_that_cannot_be_read_gives_an_empty_window() {
    // swift-objc.ts 158–159: `if (!content) return ''`.
    assert_eq!(window(None, 1), "");
}
