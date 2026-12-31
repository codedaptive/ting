// codechi:test rit
use super::lazy_route_component::lazy_route_component;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// 4fdda779 frameworks/react.ts:485-491: the module's default export, else its `Component` export.

fn route(module_source: &str, name: &str) -> (Option<String>, Vec<String>) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/App.tsx", "");
    ctx.add_file("src/Page.tsx", module_source);
    ctx.add_node(node("page", NodeKind::Function, name, name, "src/Page.tsx", Language::Tsx, 1));
    let mut reads = Vec::new();
    let id = lazy_route_component("./Page", "src/App.tsx", &ctx, &ProjectConfig::default(), &mut reads);
    (id, reads)
}

#[test]
fn default_export() {
    let (id, reads) = route("export default function Page() {}", "Page");
    assert_eq!(id.as_deref(), Some("page"));
    assert_eq!(reads, vec!["src/Page.tsx"]);
}

#[test]
fn component_export_when_there_is_no_default() {
    assert_eq!(route("export function Component() {}", "Component").0.as_deref(), Some("page"));
}

#[test]
fn neither_export_is_none() {
    assert_eq!(route("export function Other() {}", "Other").0, None);
}
