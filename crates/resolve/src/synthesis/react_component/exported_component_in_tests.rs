// codechi:test rit
use std::collections::BTreeSet;

use super::exported_component_in::exported_component_in;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// 4fdda779 frameworks/react.ts:524-604.

fn card(ctx: &mut MemoryContext, id: &str, file: &str) {
    ctx.add_node(node(id, NodeKind::Function, "Card", "Card", file, Language::Tsx, 1));
}

fn lookup(ctx: &MemoryContext, file: &str, name: &str, visited: &BTreeSet<String>) -> (Option<String>, Vec<String>) {
    let mut reads = Vec::new();
    let id = exported_component_in(file, name, ctx, &ProjectConfig::default(), visited, &mut reads);
    (id, reads)
}

#[test]
fn one_wildcard_forwards_the_name_and_reads_in_order() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/index.ts", "export * from './a';");
    ctx.add_file("src/a.tsx", "export function Card() {}");
    card(&mut ctx, "card-a", "src/a.tsx");
    let (id, reads) = lookup(&ctx, "src/index.ts", "Card", &BTreeSet::new());
    assert_eq!(id.as_deref(), Some("card-a"));
    assert_eq!(reads, vec!["src/index.ts", "src/a.tsx"]);
}

#[test]
fn name_two_wildcards_forward_is_exported_by_neither() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/index.ts", "export * from './a';\nexport * from './b';");
    ctx.add_file("src/a.tsx", "export function Card() {}");
    ctx.add_file("src/b.tsx", "export function Card() {}");
    card(&mut ctx, "card-a", "src/a.tsx");
    card(&mut ctx, "card-b", "src/b.tsx");
    assert_eq!(lookup(&ctx, "src/index.ts", "Card", &BTreeSet::new()).0, None);
}

#[test]
fn wildcard_forwards_no_default() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/index.ts", "export * from './a';");
    ctx.add_file("src/a.tsx", "export default function Card() {}");
    card(&mut ctx, "card-a", "src/a.tsx");
    assert_eq!(lookup(&ctx, "src/index.ts", "default", &BTreeSet::new()).0, None);
}

#[test]
fn own_export_hides_a_wildcard() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/index.tsx", "export * from './a';\nexport function Card() {}");
    ctx.add_file("src/a.tsx", "export function Card() {}");
    card(&mut ctx, "card-a", "src/a.tsx");
    card(&mut ctx, "card-own", "src/index.tsx");
    assert_eq!(lookup(&ctx, "src/index.tsx", "Card", &BTreeSet::new()).0.as_deref(), Some("card-own"));
}

#[test]
fn visited_file_or_too_many_hops_gives_up() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/a.tsx", "export function Card() {}");
    card(&mut ctx, "card-a", "src/a.tsx");
    let visited = BTreeSet::from(["src/a.tsx".to_string()]);
    assert_eq!(lookup(&ctx, "src/a.tsx", "Card", &visited), (None, Vec::new()));
    let far: BTreeSet<String> = (0..5).map(|i| format!("src/{i}.ts")).collect();
    assert_eq!(lookup(&ctx, "src/a.tsx", "Card", &far), (None, Vec::new()));
}
