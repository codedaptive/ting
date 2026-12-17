// codechi:test zut
use super::extract_liquid;
use ::kernel::ids::node_id;
use ::shared::NodeKind;

fn constants(code: &str) -> Vec<(String, u32, u32, u32, u32)> {
    let result = extract_liquid("sections/header.liquid", code);
    result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Constant)
        .map(|n| (n.name.clone(), n.start_line, n.end_line, n.start_column, n.end_column))
        .collect()
}

#[test]
fn a_schema_block_is_a_constant_named_by_its_json() {
    let code = "<div></div>\n  {% schema %}\n{\"name\": \"Header\", \"settings\": []}\n{% endschema %}\n";
    assert_eq!(constants(code), [("Header".to_string(), 2, 4, 2, 0)]);
    let result = extract_liquid("sections/header.liquid", code);
    let schema = &result.nodes[1];
    assert_eq!(schema.qualified_name, "sections/header.liquid::schema:Header");
    assert_eq!(schema.id, node_id("sections/header.liquid", "constant", "schema:Header", 2));
    assert_eq!((schema.docstring.as_deref(), schema.signature.as_deref()), (None, None));
    assert!(result.edges.iter().any(|e| e.source == result.nodes[0].id && e.target == schema.id));
}

#[test]
fn a_schema_that_is_not_strict_json_is_named_schema() {
    assert_eq!(constants("{%- schema -%}{\"name\": \"X\",}{%- endschema -%}")[0].0, "schema");
    assert_eq!(constants("{% schema %}{% endschema %}")[0].0, "schema");
}

#[test]
fn no_schema_written_inside_a_comment_or_raw_region() {
    // extraction.test.ts: 'indexes no schema written inside comment / raw'.
    for tag in ["comment", "raw"] {
        let code = [
            format!("{{% {tag} %}}"), "{% schema %}".into(), "{\"name\": \"Ghost\"}".into(), "{% endschema %}".into(),
            format!("{{% end{tag} %}}"), format!("{{%- {tag} -%}}{{% schema %}}{{%- end{tag} -%}}"), "{% schema %}".into(),
            "{\"name\": \"Live\"}".into(), "{% endschema %}".into(),
        ]
        .join("\n");
        let got: Vec<_> = constants(&code).into_iter().map(|c| (c.0, c.1)).collect();
        assert_eq!(got, [("Live".to_string(), 7)], "{tag}");
    }
}
