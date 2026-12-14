//! The fork's `extraction.test.ts` "Astro Extraction" and the Astro case of `sfc-component-owns-script.test.ts`.

use extract_astro::extract_astro;
use ::shared_model::EdgeKind;
use ::shared_model::ExtractionResult;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;

fn find<'a>(r: &'a ExtractionResult, kind: NodeKind, name: Option<&str>) -> Option<&'a Node> {
    r.nodes.iter().find(|n| n.kind == kind && name.is_none_or(|name| n.name == name))
}

fn refs(r: &ExtractionResult, kind: EdgeKind) -> Vec<(&str, u32)> {
    let kind = ReferenceKind::Edge(kind);
    r.unresolved_references.iter().filter(|x| x.reference_kind == kind).map(|x| (x.reference_name.as_str(), x.line)).collect()
}

#[test]
fn the_component_node() {
    let r = extract_astro("Card.astro", "---\nconst title = 'Hello';\n---\n<h1>{title}</h1>\n");
    let c = find(&r, NodeKind::Component, None).map(|c| (c.name.as_str(), c.language, c.is_exported));
    assert_eq!(c, Some(("Card", Language::Astro, Some(true))));
}

#[test]
fn frontmatter_symbols_at_their_file_lines() {
    let src = "---\nimport { formatDate } from '../utils/format';\n\nfunction getIconNode(name: string): string {\n  return name;\n}\n\nconst { title } = Astro.props;\n---\n<span>{title}</span>\n";
    let r = extract_astro("navs.astro", src);
    let f = find(&r, NodeKind::Function, Some("getIconNode")).map(|n| (n.language, n.start_line));
    assert_eq!(f, Some((Language::Astro, 4)));
    assert_eq!(find(&r, NodeKind::Import, None).map(|n| n.start_line), Some(2));
    let s = "---\nexport async function getStaticPaths() {\n  return [];\n}\nconst { slug } = Astro.params;\n---\n<p>{slug}</p>\n";
    let r = extract_astro("[slug].astro", s);
    assert_eq!(find(&r, NodeKind::Function, Some("getStaticPaths")).and_then(|n| n.is_exported), Some(true));
}

#[test]
fn template_calls_and_component_tags() {
    let r = extract_astro("Stamp.astro", "---\nimport { formatDate } from '../utils/format';\nconst date = new Date();\n---\n<time>{formatDate(date)}</time>\n");
    assert!(refs(&r, EdgeKind::Calls).contains(&("formatDate", 5)));
    let src = "---\nimport Layout from '../layouts/Layout.astro';\nimport PostCard from '../components/PostCard.astro';\n---\n<Layout title=\"Home\">\n  <PostCard />\n  <Fragment slot=\"head\" />\n  <div class=\"plain-html\" />\n</Layout>\n";
    let r = extract_astro("index.astro", src);
    let names: Vec<&str> = refs(&r, EdgeKind::References).into_iter().map(|(n, _)| n).collect();
    assert!(names.contains(&"Layout") && names.contains(&"PostCard"));
    assert!(!names.contains(&"Fragment") && !names.contains(&"div"));
}

#[test]
fn no_template_patterns_from_frontmatter_script_or_style() {
    let src = "---\n// <FakeComponent /> inside frontmatter comment\nconst x = { y: maybeCall(1) };\n---\n<div>real</div>\n<script>\n  const z = { w: scriptCall(2) };\n</script>\n<style>\n  .a { color: red; }\n</style>\n";
    let r = extract_astro("Guard.astro", src);
    assert!(!refs(&r, EdgeKind::References).iter().any(|(n, _)| *n == "FakeComponent"));
    assert!(refs(&r, EdgeKind::Calls).iter().filter(|(n, _)| *n == "maybeCall").count() <= 1);
}

#[test]
fn script_block_symbols_at_their_file_lines() {
    let src = "---\nconst a = 1;\n---\n<div>hi</div>\n<script>\nfunction trackView(page: string) {\n  console.log(page);\n}\n</script>\n";
    let r = extract_astro("Tracker.astro", src);
    let f = find(&r, NodeKind::Function, Some("trackView")).map(|n| (n.start_line, n.language));
    assert_eq!(f, Some((6, Language::Astro)));
}

#[test]
fn a_template_only_file_and_an_unclosed_fence() {
    let r = extract_astro("Static.astro", "<div>Static content</div>\n");
    let mut kinds: Vec<&str> = r.nodes.iter().map(|n| n.kind.as_str()).collect();
    kinds.sort();
    assert_eq!(kinds, ["component", "file"]);
    let r = extract_astro("Broken.astro", "---\nconst broken = true;\n<div>never closed</div>\n");
    assert!(find(&r, NodeKind::Component, None).is_some());
    assert!(r.nodes.iter().all(|n| n.name != "broken"));
}

#[test]
fn frontmatter_is_the_component_s_doing() {
    let r = extract_astro("Contained.astro", "---\nconst value = 42;\n---\n<div>{value}</div>\n");
    let id = find(&r, NodeKind::Component, None).map(|c| c.id.clone()).unwrap_or_default();
    assert!(r.edges.iter().any(|e| e.source == id && e.kind == EdgeKind::Contains));
    let r = extract_astro("src/pages/blog.astro", "---\nconst posts = await getCollection('blog');\n---\n<ul>{posts.map((p) => <li>{p.title}</li>)}</ul>\n");
    let id = find(&r, NodeKind::Component, None).map(|c| c.id.clone()).unwrap_or_default();
    let from: Vec<&str> =
        r.unresolved_references.iter().filter(|x| x.reference_name == "getCollection").map(|x| x.from_node_id.as_str()).collect();
    assert_eq!(from, [id.as_str()]);
}

/// The fork's astro-extractor.ts: a self-closing tag covers nothing, its attributes are template expressions.
#[test]
fn a_call_in_a_self_closing_script_s_attribute_is_the_component_s() {
    let src = "<script is:inline set:html={serializeJsonLd(schema)} />\n<div>hi</div>\n<script>\nconst a = 1;\n</script>\n";
    let r = extract_astro("Seo.astro", src);
    let id = find(&r, NodeKind::Component, None).map(|c| c.id.clone()).unwrap_or_default();
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    let from: Vec<(&str, u32)> = r
        .unresolved_references
        .iter()
        .filter(|x| x.reference_name == "serializeJsonLd" && x.reference_kind == calls)
        .map(|x| (x.from_node_id.as_str(), x.line))
        .collect();
    assert_eq!(from, [(id.as_str(), 1)]);
}
