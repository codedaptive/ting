// codechi:test rit
use ::extract_base::markup::markup_node;
use super::vue_template_call_refs;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn a_bare_call_to_an_own_method_is_an_edge_and_the_rest_references() {
    let source = "<template>\n  <p>{{ total(items) }}</p>\n  <b @click=\"form.submit(f)\">{{ fmt(x) }}</b>\n</template>\n";
    let units: Vec<u16> = source.encode_utf16().collect();
    let component = markup_node("component:c".into(), NodeKind::Component, "Options", "Options.vue::Options".into(), "Options.vue", Language::Vue, 0);
    let total = markup_node("method:t".into(), NodeKind::Method, "total", "Options::total".into(), "Options.vue", Language::Vue, 0);
    let submit = markup_node("method:s".into(), NodeKind::Method, "submit", "Options::submit".into(), "Options.vue", Language::Vue, 0);
    let (edges, refs) = vue_template_call_refs(&units, &[component.clone(), total, submit], &component, "Options.vue");
    let edges: Vec<(&str, &str, EdgeKind, Option<u32>, Option<u32>)> =
        edges.iter().map(|e| (e.source.as_str(), e.target.as_str(), e.kind, e.line, e.column)).collect();
    assert_eq!(edges, [("component:c", "method:t", EdgeKind::Calls, Some(2), Some(8))]);
    let refs: Vec<(&str, u32, u32)> = refs.iter().map(|r| (r.reference_name.as_str(), r.line, r.column)).collect();
    assert_eq!(refs, [("form.submit", 3, 13), ("fmt", 3, 32)]);
}
