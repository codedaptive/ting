// codechi:test rit
//! Liquid cases on `extract_liquid` directly: the fork's `__tests__/extraction.test.ts` at f2b04c92
//! (`describe('Liquid imports')` and the same-line declarations case), and name cases from 4fdda779.

use super::extract_liquid;
use ::kernel::ids::node_id;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Node;
use ::shared::NodeKind;

fn of_kind(result: &ExtractionResult, kind: NodeKind) -> Vec<&Node> {
    result.nodes.iter().filter(|n| n.kind == kind).collect()
}

fn names(result: &ExtractionResult, kind: NodeKind) -> Vec<String> {
    of_kind(result, kind).iter().map(|n| n.name.clone()).collect()
}

fn ref_names(result: &ExtractionResult) -> Vec<String> {
    result.unresolved_references.iter().map(|r| r.reference_name.clone()).collect()
}

#[test]
fn render_section_and_include_tags_give_imports_with_the_tag_as_signature() {
    for (path, code, name, tag) in [
        ("template.liquid", "{% render 'loading-spinner' %}", "loading-spinner", "render"),
        ("layout/theme.liquid", "{% section 'header' %}", "header", "section"),
        ("snippets/header.liquid", "{% include 'icon-cart' %}", "icon-cart", "include"),
        ("snippets/product.liquid", "{%- render 'price' -%}", "price", "render"),
    ] {
        let result = extract_liquid(path, code);
        let import = of_kind(&result, NodeKind::Import)[0];
        assert_eq!(import.name, name);
        assert!(import.signature.as_deref().is_some_and(|s| s.contains(tag)), "{code}");
    }
}

#[test]
fn tags_inside_a_liquid_block_are_read() {
    let code = "{% liquid\n  assign heading = section.settings.title\n  render 'card', title: heading\n%}";
    let result = extract_liquid("sections/featured.liquid", code);
    assert!(names(&result, NodeKind::Import).contains(&"card".to_string()));
    assert!(names(&result, NodeKind::Variable).contains(&"heading".to_string()));
    let result = extract_liquid("layout/theme.liquid", "{% liquid\n  section 'header'\n%}");
    assert_eq!(names(&result, NodeKind::Import), ["header"]);
    let result = extract_liquid("sections/featured.liquid", "{%- liquid\n  render 'card'\n-%}");
    assert_eq!(names(&result, NodeKind::Import), ["card"]);
}

#[test]
fn a_capture_declares_a_variable_in_each_spelling() {
    for (code, name, line, column) in [
        ("{% capture captured %}Hello{% endcapture %}", "captured", 1, 0),
        ("{%- capture trimmed -%}Hi{%- endcapture -%}", "trimmed", 1, 0),
        ("{% capture tight-%}Hi{% endcapture %}", "tight", 1, 0),
        ("<p>{% capture 'single' %}Hi{% endcapture %}</p>", "single", 1, 3),
        ("{% capture \"double\" %}Hi{% endcapture %}", "double", 1, 0),
        ("{% liquid\n  capture bare\n    echo \"Hi\"\n  endcapture\n%}", "bare", 2, 2),
        ("{% liquid\r\n  capture crlf # a note\r\n  endcapture\r\n%}", "crlf", 2, 2),
        ("{%- liquid\n  capture 'quoted_line'\n  endcapture\n-%}", "quoted_line", 2, 2),
        ("{% capture title-text %}Hi{% endcapture %}", "title-text", 1, 0),
        ("{% capture title-text-%}Hi{% endcapture %}", "title-text", 1, 0),
        ("{%- capture title-text -%}Hi{%- endcapture -%}", "title-text", 1, 0),
        ("{% capture 'hero-alt' %}Hi{% endcapture %}", "hero-alt", 1, 0),
        ("{% liquid\n  capture hero-alt\n  endcapture\n%}", "hero-alt", 2, 2),
    ] {
        let result = extract_liquid("sections/card.liquid", code);
        let vars = of_kind(&result, NodeKind::Variable);
        let got: Vec<_> = vars.iter().map(|n| (n.name.as_str(), n.qualified_name.as_str(), n.start_line, n.start_column)).collect();
        assert_eq!(got, [(name, format!("sections/card.liquid::{name}").as_str(), line, column)], "{code:?}");
        let file = &result.nodes[0];
        assert!(result.edges.iter().any(|e| e.source == file.id && e.target == vars[0].id && e.kind == EdgeKind::Contains));
    }
}

#[test]
fn no_capture_from_comments_raw_regions_prose_or_a_nameless_tag() {
    let code = [
        "{% comment %}{% capture ghost %}x{% endcapture %}{% endcomment %}",
        "{%- raw -%}{% capture ghost %}x{% endcapture %}{%- endraw -%}",
        "{% # capture ghost %}",
        "{% liquid", "  # capture ghost", "  comment", "  capture ghost", "  endcomment", "%}",
        "{% capture %}x{% endcapture %}",
        "<p>We capture ghost moments.</p>",
        "{% assign text = \"{% capture ghost %}\" %}",
    ]
    .join("\n");
    assert_eq!(names(&extract_liquid("sections/card.liquid", &code), NodeKind::Variable), ["text"]);
}

#[test]
fn an_assign_name_with_a_hyphen_is_read_whole() {
    let code = [
        "{% assign title-text = 'Sale' %}",
        "{%- assign page-title=page.title -%}",
        "{% liquid",
        "  assign hero-image = section.settings.image",
        "%}",
    ]
    .join("\n");
    let result = extract_liquid("sections/card.liquid", &code);
    let got: Vec<_> = of_kind(&result, NodeKind::Variable).iter().map(|n| (n.name.as_str(), n.start_line)).collect();
    assert_eq!(got, [("title-text", 1), ("page-title", 2), ("hero-image", 4)]);
}

#[test]
fn a_name_is_never_cut_short() {
    let code = [
        "{% capture ghost.name %}x{% endcapture %}",
        "{% capture ghost-name.x %}x{% endcapture %}",
        "{% assign ghost.name = 1 %}",
        "{% assign ghost-name.x = 1 %}",
    ]
    .join("\n");
    assert!(of_kind(&extract_liquid("sections/card.liquid", &code), NodeKind::Variable).is_empty());
}

#[test]
fn a_trimmed_capture_ends_at_the_end_of_the_full_match() {
    let result = extract_liquid("sections/card.liquid", "{% capture title-text-%}Hi{% endcapture %}");
    let ends: Vec<_> = of_kind(&result, NodeKind::Variable).iter().map(|n| n.end_column).collect();
    assert_eq!(ends, [21]);
}

#[test]
fn an_assign_and_captures_of_one_name_on_one_line_stay_apart() {
    let code = "{% assign title = 1 %}{% capture title %}one{% endcapture %}{% capture title %}two{% endcapture %}";
    let result = extract_liquid("sections/card.liquid", code);
    let vars = of_kind(&result, NodeKind::Variable);
    let first = code.find("{% capture").unwrap_or_default() as u32;
    let last = code.rfind("{% capture").unwrap_or_default() as u32;
    let got: Vec<_> = vars.iter().map(|n| (n.name.as_str(), n.start_column)).collect();
    assert_eq!(got, [("title", 0), ("title", first), ("title", last)]);
    let ids: std::collections::HashSet<_> = vars.iter().map(|n| &n.id).collect();
    assert_eq!(ids.len(), 3);
    assert_eq!(vars[0].id, node_id("sections/card.liquid", "variable", "title", 1));
}

#[test]
fn the_tags_inside_a_capture_are_still_read() {
    let code = "{% capture card_html %}{% render 'card' %}{% assign inner = 1 %}{% endcapture %}";
    let result = extract_liquid("sections/product.liquid", code);
    let mut vars = names(&result, NodeKind::Variable);
    vars.sort();
    assert_eq!(vars, ["card_html", "inner"]);
    assert_eq!(ref_names(&result), ["snippets/card.liquid"]);
}

#[test]
fn a_tag_in_a_liquid_block_has_its_real_line_and_both_spellings_count() {
    let result = extract_liquid("sections/featured.liquid", "<div>\n{% liquid\n  assign x = 1\n  render 'card'\n%}");
    assert_eq!(of_kind(&result, NodeKind::Import)[0].start_line, 4);
    let result = extract_liquid("sections/featured.liquid", "{% render 'card' %}\n{% liquid\n  render 'card'\n%}");
    let lines: Vec<u32> = of_kind(&result, NodeKind::Import).iter().map(|n| n.start_line).collect();
    assert_eq!(lines, [1, 3]);
}

#[test]
fn a_bare_render_outside_a_liquid_block_is_not_a_tag() {
    let code = "<p>We render the card below.</p>\n{{ product | render_as: 'card' }}";
    assert!(names(&extract_liquid("sections/featured.liquid", code), NodeKind::Import).is_empty());
}

#[test]
fn tag_like_strings_and_inline_comments_are_not_scanned_twice() {
    let code = [
        "{% assign example = \"{% render 'ghost'\" %}",
        "{% # {% render 'ghost' %}",
        "{% liquid", "  assign example = \"{% include 'ghost'\"", "  # section 'ghost'", "  echo 'render ghost'", "%}",
        "{% liquid render 'live' %}", "{% liquid include 'after' %}",
    ]
    .join("\n");
    let result = extract_liquid("sections/featured.liquid", &code);
    let got: Vec<_> = of_kind(&result, NodeKind::Import).iter().map(|n| (n.name.clone(), n.start_line, n.start_column)).collect();
    assert_eq!(got, [("live".to_string(), 8, 10), ("after".to_string(), 9, 10)]);
    assert_eq!(ref_names(&result), ["snippets/live.liquid", "snippets/after.liquid"]);
}
