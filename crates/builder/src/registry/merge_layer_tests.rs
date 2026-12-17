// codechi:test zit
use super::{merge_layer::merge_layer, ProjectKind, ProjectLayer, RegisterOptions};
use std::io::ErrorKind;

type Want = Result<Option<ProjectLayer>, String>;

const OVERLAY_REFUSED: &str = "/r is registered as an overlay over /old/base";
const INDEX_REFUSED: &str = "/r is registered as an index over /old/base";

fn layer(root: &str, kind: ProjectKind, base: &str) -> ProjectLayer {
    ProjectLayer { root: root.into(), kind, base: base.into() }
}

fn refused(message: &str) -> Want {
    Err(format!("{:?}: {message}", ErrorKind::InvalidInput))
}

#[test]
fn zut_merge_layer_rules() {
    use ProjectKind::{Index, Overlay};
    let overlay = || Some(layer("/old/root", Overlay, "/old/base"));
    let index = || Some(layer("/old/root", Index, "/old/base"));
    type Row = (&'static str, Option<ProjectLayer>, Option<ProjectKind>, Option<&'static str>, Want);
    let cases: [Row; 17] = [
        ("overlay layer, nothing given", overlay(), None, None, Ok(Some(layer("/r", Overlay, "/old/base")))),
        ("overlay layer, overlay over its base", overlay(), Some(Overlay), Some("/old/base"), Ok(Some(layer("/r", Overlay, "/old/base")))),
        ("overlay layer, overlay with no base", overlay(), Some(Overlay), None, Ok(Some(layer("/r", Overlay, "/old/base")))),
        ("overlay layer, its base only", overlay(), None, Some("/old/base"), Ok(Some(layer("/r", Overlay, "/old/base")))),
        ("overlay layer, another base", overlay(), None, Some("/b"), refused(OVERLAY_REFUSED)),
        ("overlay layer, overlay over another base", overlay(), Some(Overlay), Some("/b"), refused(OVERLAY_REFUSED)),
        ("overlay layer, index", overlay(), Some(Index), None, refused(OVERLAY_REFUSED)),
        ("index layer, nothing given", index(), None, None, Ok(Some(layer("/r", Index, "/old/base")))),
        ("index layer, index over its base", index(), Some(Index), Some("/old/base"), Ok(Some(layer("/r", Index, "/old/base")))),
        ("index layer, index over another base", index(), Some(Index), Some("/b"), refused(INDEX_REFUSED)),
        ("index layer, overlay over its base", index(), Some(Overlay), Some("/old/base"), refused(INDEX_REFUSED)),
        ("no layer, nothing given", None, None, None, Ok(None)),
        ("no layer, index", None, Some(Index), None, Ok(None)),
        ("no layer, overlay over a base", None, Some(Overlay), Some("/b"), Ok(Some(layer("/r", Overlay, "/b")))),
        ("no layer, index over a base", None, Some(Index), Some("/b"), Ok(Some(layer("/r", Index, "/b")))),
        ("no layer, overlay with no base", None, Some(Overlay), None, refused("an overlay is registered over a base")),
        ("no layer, base only", None, None, Some("/b"), refused("a base is given with its kind, index or overlay")),
    ];
    let mut failures = Vec::new();
    for (name, existing, kind, base, want) in cases {
        let opts = RegisterOptions { kind, base: base.map(Into::into), ..RegisterOptions::default() };
        let got = merge_layer(existing, "/r", &opts).map_err(|e| format!("{:?}: {e}", e.kind()));
        if got != want {
            failures.push(format!("{name}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
