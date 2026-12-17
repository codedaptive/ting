// codechi:test rit
use super::extract_astro_routes::extract_astro_routes;
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

#[test]
fn zut_every_node_carries_the_given_time() {
    let result = extract_astro_routes("src/pages/about.astro", "", 1_234_567);
    assert_eq!(result.nodes.len(), 1);
    for node in result.nodes {
        assert_eq!(node.updated_at, 1_234_567);
    }
}

// Fork frameworks.test.ts:2087-2096; astro.ts:112-126.
#[test]
fn zut_excludes_non_pages_underscore_segments_configs_and_other_extensions() {
    for file in ["src/pages/_partial.astro", "src/pages/blog/_components/Card.astro", "src/pages/vite.config.ts", "src/components/Button.astro", "docs/pages/guide.astro", "src/pages/readme.md", "src/pages/a.tsx"] {
        let result = extract_astro_routes(file, "export const GET = 1", 0);
        assert!(result.nodes.is_empty(), "{file}");
        assert!(result.references.is_empty(), "{file}");
    }
}

// Fork astro.ts:104-158; frameworks.test.ts:2064-2085; the fork's route nodes for AstroPaper's pages.
#[test]
fn zut_astropaper_routes_have_exact_ids_names_and_languages() {
    for (file, name, id, lang) in [
        ("src/pages/404.astro", "/404", "route:src/pages/404.astro:/404:1", Language::Astro),
        ("src/pages/about.astro", "/about", "route:src/pages/about.astro:/about:1", Language::Astro),
        ("src/pages/archives/index.astro", "/archives", "route:src/pages/archives/index.astro:/archives:1", Language::Astro),
        ("src/pages/index.astro", "/", "route:src/pages/index.astro:/:1", Language::Astro),
        ("src/pages/og.png.ts", "/og.png", "route:src/pages/og.png.ts:/og.png:1", Language::Typescript),
        ("src/pages/posts/[...page].astro", "/posts/*page", "route:src/pages/posts/[...page].astro:/posts/*page:1", Language::Astro),
        ("src/pages/posts/[...slug]/index.astro", "/posts/*slug", "route:src/pages/posts/[...slug]/index.astro:/posts/*slug:1", Language::Astro),
        ("src/pages/posts/[...slug]/index.png.ts", "/posts/*slug/index.png", "route:src/pages/posts/[...slug]/index.png.ts:/posts/*slug/index.png:1", Language::Typescript),
        ("src/pages/robots.txt.ts", "/robots.txt", "route:src/pages/robots.txt.ts:/robots.txt:1", Language::Typescript),
        ("src/pages/rss.xml.ts", "/rss.xml", "route:src/pages/rss.xml.ts:/rss.xml:1", Language::Typescript),
        ("src/pages/search.astro", "/search", "route:src/pages/search.astro:/search:1", Language::Astro),
        ("src/pages/tags/[tag]/[...page].astro", "/tags/:tag/*page", "route:src/pages/tags/[tag]/[...page].astro:/tags/:tag/*page:1", Language::Astro),
        ("src/pages/tags/index.astro", "/tags", "route:src/pages/tags/index.astro:/tags:1", Language::Astro),
    ] {
        let result = extract_astro_routes(file, "", 0);
        assert_eq!(result.nodes.len(), 1, "{file}");
        let route = &result.nodes[0];
        assert_eq!((&*route.id, &*route.name, route.language), (id, name, lang));
        assert_eq!(route.kind, NodeKind::Route);
        assert_eq!((route.start_line, route.end_line, route.start_column, route.end_column), (1, 1, 0, 0));
    }
}

// Fork astro.ts:109-145; page-component.ts:17-35.
#[test]
fn zut_windows_page_route_retains_original_path_and_component_reference() {
    let result = extract_astro_routes(r"app\src\pages\blog\index.astro", "<p>blog</p>", 0);
    assert_eq!(result.nodes.len(), 1);
    let n = &result.nodes[0];
    assert_eq!(n.id, r"route:app\src\pages\blog\index.astro:/blog:1");
    assert_eq!(n.qualified_name, r"app\src\pages\blog\index.astro::route:/blog");
    let r = &result.references[0];
    assert_eq!(r.from_node_id, r"route:app\src\pages\blog\index.astro:/blog:1");
    assert_eq!(r.reference_name, "index");
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls));
    assert_eq!(r.candidates, Some(vec!["index".to_owned()]));
}

// Fork astro.ts:147-163; file-routed-page-component.test.ts:43-45,98-104.
#[test]
fn zut_endpoint_exported_verbs_are_references_with_raw_lines() {
    let result = extract_astro_routes("src/pages/api/hello.ts", "export const GET = async () => 1;\nexport async function POST() {}\nexport function DELETE() {}\nconst PUT = 1;\nexport const GETTING = 1;", 0);
    assert_eq!(result.nodes[0].qualified_name, "src/pages/api/hello.ts::route:/api/hello");
    assert_eq!(result.references.len(), 3);
    assert_eq!(result.references.iter().map(|r| (r.reference_name.as_str(), r.line)).collect::<Vec<_>>(), [("GET", 1), ("POST", 2), ("DELETE", 3)]);
    for r in result.references {
        assert_eq!(r.from_node_id, "route:src/pages/api/hello.ts:/api/hello:1");
        assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::References));
        assert_eq!(r.column, 0);
        assert_eq!(r.language, Language::Typescript);
    }
}
