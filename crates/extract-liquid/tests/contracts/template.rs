//! Liquid cases on `extract_liquid` directly: the fork's `__tests__/extraction.test.ts` at f2b04c92
//! (`describe('Liquid imports')` and the same-line declarations case), and name cases from 4fdda779.

use extract_liquid::extract_liquid;
use ::kernel::ids::node_id;
use ::shared_model::EdgeKind;
use ::shared_model::ExtractionResult;
use ::shared_model::Node;
use ::shared_model::NodeKind;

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

mod tags;

#[test]
fn an_unclosed_silent_region_suppresses_the_remaining_tags() {
    for start in ["raw", "comment"] {
        let source = format!("{{% render 'live' %}}{{% {start} %}}{{% render 'hidden' %}}");
        let result = extract_liquid("x.liquid", &source);
        assert_eq!(ref_names(&result), ["snippets/live.liquid"]);
    }
}
