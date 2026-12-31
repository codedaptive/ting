// codechi:test rit
//! `add_tag_reference` through `extract_liquid`, on the fork's position, silent-region and section-group cases
//! (`__tests__/extraction.test.ts` at f2b04c92).

use std::collections::HashSet;

use super::extract_liquid;
use ::shared::ExtractionResult;
use ::shared::NodeKind;

fn refs(result: &ExtractionResult) -> Vec<(String, u32, u32)> {
    result.unresolved_references.iter().map(|r| (r.reference_name.clone(), r.line, r.column)).collect()
}

#[test]
fn block_positions_hold_with_either_line_ending() {
    for newline in ["\n", "\r\n"] {
        let code = [
            "<div>", "{%- liquid", "  assign heading = 'x'", "\tinclude 'legacy'", "  render 'card'", "  section 'footer'",
            "-%}", "  {% render 'after' %}",
        ]
        .join(newline);
        let result = extract_liquid("sections/featured.liquid", &code);
        let mut spans: Vec<_> = result
            .nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Variable || n.kind == NodeKind::Import)
            .map(|n| (n.name.clone(), n.start_line, n.start_column, n.end_column))
            .collect();
        spans.sort();
        let want = [("after", 8, 2, 19), ("card", 5, 2, 15), ("footer", 6, 2, 18), ("heading", 3, 2, 18), ("legacy", 4, 1, 17)];
        assert_eq!(spans, want.map(|(n, l, s, e)| (n.to_string(), l, s, e)), "{newline:?}");
        let mut got = refs(&result);
        got.sort();
        let want = [
            ("sections/footer.liquid", 6, 2),
            ("snippets/after.liquid", 8, 2),
            ("snippets/card.liquid", 5, 2),
            ("snippets/legacy.liquid", 4, 1),
        ];
        assert_eq!(got, want.map(|(n, l, c)| (n.to_string(), l, c)), "{newline:?}");
    }
}

#[test]
fn comment_and_raw_regions_are_ignored_in_both_spellings() {
    for tag in ["comment", "raw"] {
        let code = [
            format!("{{%- {tag} -%}}"), "{% render 'ghost' %}".into(), "{% include 'ghost' %}".into(),
            "{% section 'ghost' %}".into(), "{% assign ghost = 1 %}".into(), "{% liquid".into(), "  render 'ghost'".into(),
            "%}".into(), format!("{{%- end{tag} -%}}"), "{% liquid".into(), format!("  {tag}"), "  render 'ghost'".into(),
            "  include 'ghost'".into(), "  section 'ghost'".into(), "  assign ghost = 1".into(), format!("  end{tag}"),
            "  # render 'ghost'".into(), "  render 'live'".into(), "%}".into(), "{% include 'after' %}".into(),
        ]
        .join("\n");
        let result = extract_liquid("sections/featured.liquid", &code);
        let names: Vec<&str> = result.nodes.iter().filter(|n| n.kind != NodeKind::File).map(|n| n.name.as_str()).collect();
        assert_eq!(names, ["live", "live", "after", "after"], "{tag}");
        let got: Vec<_> = result.unresolved_references.iter().map(|r| (r.reference_name.as_str(), r.line)).collect();
        assert_eq!(got, [("snippets/live.liquid", 18), ("snippets/after.liquid", 20)], "{tag}");
    }
}

#[test]
fn a_section_group_is_its_json_file() {
    for code in ["{% sections 'header-group' %}", "{%- sections \"header-group\" -%}", "{% liquid\n  sections 'header-group'\n%}"] {
        let result = extract_liquid("layout/theme.liquid", code);
        let imports: Vec<&str> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
        assert_eq!(imports, ["header-group"], "{code:?}");
        assert_eq!(result.unresolved_references[0].reference_name, "sections/header-group.json");
        assert_eq!(result.unresolved_references.len(), 1);
    }
}

#[test]
fn a_section_and_a_section_group_of_one_name_stay_apart() {
    let result = extract_liquid("layout/theme.liquid", "{% section 'header' %}{% sections 'header' %}");
    let want = [("sections/header.liquid", 1, 0), ("sections/header.json", 1, 22)];
    assert_eq!(refs(&result), want.map(|(n, l, c)| (n.to_string(), l, c)));
    let components: Vec<&str> =
        result.nodes.iter().filter(|n| n.kind == NodeKind::Component).map(|n| n.qualified_name.as_str()).collect();
    assert_eq!(components, ["layout/theme.liquid::section:header", "layout/theme.liquid::sections:header"]);
    assert_eq!(result.nodes.iter().map(|n| &n.id).collect::<HashSet<_>>().len(), result.nodes.len());
}

#[test]
fn several_imports_in_one_layout() {
    let result = extract_liquid("layout/theme.liquid", "\n{% section 'header' %}\n{% render 'loading-spinner' %}\n{% render 'cart-drawer' %}\n");
    let imports: Vec<&str> = result.nodes.iter().filter(|n| n.kind == NodeKind::Import).map(|n| n.name.as_str()).collect();
    // Snippet tags are read before section tags, as in the fork.
    assert_eq!(imports, ["loading-spinner", "cart-drawer", "header"]);
}

#[test]
fn repeated_same_line_tags_keep_distinct_ids() {
    // extraction.test.ts: 'persists repeated same-line declarations in template.liquid'; columns are UTF-16 units.
    let code = "\u{e9}\u{1F600} {% render \"x\" %}{% render \"x\" %}{% assign v = 1 %}{% assign v = 2 %}";
    let result = extract_liquid("template.liquid", code);
    let xs: Vec<_> = result.nodes.iter().filter(|n| n.name == "x" && n.kind == NodeKind::Component).collect();
    assert_eq!(xs.len(), 2);
    assert_ne!(xs[0].id, xs[1].id);
    assert_eq!((xs[0].start_column, xs[1].start_column), (4, 20));
    assert_eq!(xs[1].id, format!("{}:20", xs[0].id));
    assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Import && n.name == "x").count(), 2);
    assert_eq!(result.nodes.iter().filter(|n| n.name == "v").count(), 2);
    for node in &xs {
        assert!(result.edges.iter().any(|e| e.target == node.id && e.source == result.nodes[0].id));
    }
}
