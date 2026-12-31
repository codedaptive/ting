// codechi:test rit
use super::markup_ref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

#[test]
fn carries_the_file_and_language() {
    let r = markup_ref("component:1", "Modal", EdgeKind::References, 4, 3, "App.svelte", Language::Svelte);
    assert_eq!((r.from_node_id.as_str(), r.reference_name.as_str()), ("component:1", "Modal"));
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::References));
    assert_eq!((r.line, r.column), (4, 3));
    assert_eq!((r.file_path.as_deref(), r.language), (Some("App.svelte"), Some(Language::Svelte)));
    assert_eq!((r.candidates, r.row_id), (None, None));
}
