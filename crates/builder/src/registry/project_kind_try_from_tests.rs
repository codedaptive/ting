// codechi:test zit
use super::ProjectKind;
use ::store::schema::{LAYER_KIND_INDEX, LAYER_KIND_OVERLAY};

#[test]
fn zut_project_kind_parses_the_store_spellings() {
    let cases: [(&str, Option<ProjectKind>); 4] = [
        (LAYER_KIND_INDEX, Some(ProjectKind::Index)),
        (LAYER_KIND_OVERLAY, Some(ProjectKind::Overlay)),
        ("Overlay", None),
        ("", None),
    ];
    let mut failures = Vec::new();
    for (value, want) in cases {
        match (ProjectKind::try_from(value.to_owned()), want) {
            (Ok(kind), Some(want)) if kind == want => {}
            (Err(error), None) if error.contains(&format!("{value:?}")) => {}
            (got, _) => failures.push(format!("{value:?}: got {got:?}, want {want:?}")),
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
