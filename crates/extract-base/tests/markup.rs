use extract_base::sfc::{covered_lines, expression_calls, markup_ref, pascal_tag_refs, sfc_skeleton};
use shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};

#[test]
fn body_ranges_include_both_ends_and_skip_empty_tags() {
    let text = b"<script/>\n<style>\nx\n</style>\n<script>x</script>";
    assert_eq!(covered_lines(text), [(1, 3), (4, 4)]);
    assert!(covered_lines(b"<script/>").is_empty());
}

#[test]
fn expressions_keep_offsets_and_dotted_names() {
    assert_eq!(expression_calls(b"f (x) + a.b()"), [("f".into(), 0), ("a.b".into(), 8)]);
    assert!(expression_calls(b"just a.value").is_empty());
}

#[test]
fn markup_references_carry_the_origin() {
    let r = markup_ref("owner", "go", EdgeKind::Calls, 1, 0, "a.vue", Language::Vue);
    assert_eq!((r.from_node_id.as_str(), r.reference_name.as_str()), ("owner", "go"));
    assert_eq!((r.line, r.column), (1, 0));
    assert_eq!(r.file_path.as_deref(), Some("a.vue"));
    assert_eq!(r.language, Some(Language::Vue));
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::Calls));
    assert!(r.row_id.is_none() && r.candidates.is_none());
}

#[test]
fn tags_skip_builtins_closing_tags_and_covered_lines() {
    let tags = pascal_tag_refs(b"<Skip><div><A/></A>\n<B>\n<C>", &[(1, 1)], &["Skip"], "id", "x.astro", Language::Astro);
    let places: Vec<_> = tags.iter().map(|r| (r.reference_name.as_str(), r.line, r.column)).collect();
    assert_eq!(places, [("A", 1, 12), ("C", 3, 1)]);
}

#[test]
fn empty_component_starts_with_one_containment_edge() {
    let (result, id) = sfc_skeleton("a.vue", b"", Language::Vue, "vue", 5);
    assert_eq!(result.nodes.len(), 2);
    assert_eq!((result.nodes[0].kind, result.nodes[1].kind), (NodeKind::File, NodeKind::Component));
    assert_eq!(result.nodes[1].id, id);
    assert_eq!(result.edges.len(), 1);
    assert_eq!(result.edges[0].kind, EdgeKind::Contains);
    assert_eq!(result.edges[0].source, result.nodes[0].id);
    assert_eq!(result.edges[0].target, id);
}
