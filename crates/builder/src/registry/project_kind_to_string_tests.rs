// codechi:test zut
use super::ProjectKind;
use ::store::schema::{LAYER_KIND_INDEX, LAYER_KIND_OVERLAY};

#[test]
fn zut_project_kind_to_string_is_the_store_spelling() {
    let cases = [(ProjectKind::Index, LAYER_KIND_INDEX), (ProjectKind::Overlay, LAYER_KIND_OVERLAY)];
    let failures: Vec<String> = cases
        .into_iter()
        .filter_map(|(kind, want)| {
            let got = String::from(kind);
            (got != want).then(|| format!("{kind:?}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
