// codechi:test rit
use super::read_node_span_match::read_node_span_match;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};
use regex::Regex;

// Fork terraform.ts:224-235.
#[test]
fn zut_read_node_span_match_reads_the_first_capture_inside_the_span() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "main.tf",
        "  source = \"./before\"\nmodule \"a\" {\n  source = \"./first\"\n  source = \"./second\"\n}\n",
    );
    ctx.add_file("tail.tf", &format!("{}  source = \"./tail\"\n", "x\n".repeat(11)));
    let re = Regex::new(r#"^\s*source\s*=\s*"([^"]+)""#).unwrap();
    // `node` spans start_line..=start_line + 10.
    let rows = [
        ("span skips earlier lines", "main.tf", 2, Some("./first")),
        ("span starting on the match", "main.tf", 1, Some("./before")),
        ("line after the span", "tail.tf", 1, None),
        ("span past the file's end", "tail.tf", 5, Some("./tail")),
        ("unreadable file", "missing.tf", 1, None),
    ];
    for (label, path, start, expected) in rows {
        let n = node("m", NodeKind::Module, "a", "module.a", path, Language::Terraform, start);
        assert_eq!(read_node_span_match(&n, &re, &ctx).as_deref(), expected, "{label}");
    }
}
