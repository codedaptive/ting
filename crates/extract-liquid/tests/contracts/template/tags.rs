use super::*;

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
