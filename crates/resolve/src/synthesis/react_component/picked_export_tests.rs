// codechi:test rit
use super::picked_export::picked_export;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// 4fdda779 frameworks/react.ts:500-507: the export named `name` of the module `spec` loads.

fn pick(name: &str) -> (Option<String>, Vec<String>) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.tsx", "");
    ctx.add_file("src/charts.tsx", "export function Bar() {}\nexport default function Pie() {}");
    ctx.add_node(node("bar", NodeKind::Function, "Bar", "Bar", "src/charts.tsx", Language::Tsx, 1));
    ctx.add_node(node("pie", NodeKind::Function, "Pie", "Pie", "src/charts.tsx", Language::Tsx, 2));
    let mut reads = Vec::new();
    let id = picked_export("./charts", name, "src/App.tsx", &ctx, &ProjectConfig::default(), &mut reads);
    (id, reads)
}

#[test]
fn named_export_is_picked() {
    let (id, reads) = pick("Bar");
    assert_eq!(id.as_deref(), Some("bar"));
    assert_eq!(reads, vec!["src/charts.tsx"]);
}

#[test]
fn missing_export_is_none() {
    assert_eq!(pick("Line").0, None);
}
