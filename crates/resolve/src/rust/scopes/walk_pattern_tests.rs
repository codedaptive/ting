// codechi:test zit
use super::pair_brackets::pair_brackets;
use super::rust_pattern_site::RustPatternSite;
use super::walk_pattern::walk_pattern;

fn bound(code: &str) -> Vec<(String, usize, Option<RustPatternSite>)> {
    let close = pair_brackets(code);
    let mut out = Vec::new();
    walk_pattern(code, 0, code.len(), &close, None, &mut |name, at, site| {
        out.push((name.to_string(), at, site))
    });
    out
}

fn site(path: &str, index: Option<usize>, field: Option<&str>) -> Option<RustPatternSite> {
    Some(RustPatternSite { path: path.into(), index, field: field.map(String::from) })
}

#[test]
fn a_variant_pattern_binds_its_fields_by_position() {
    assert_eq!(
        bound("Commands::Build(opts, _)"),
        [("opts".to_string(), 16, site("Commands::Build", Some(0), None))]
    );
}

#[test]
fn a_struct_pattern_binds_its_fields_by_name() {
    let got = bound("Point { x, y: ref inner, .. }");
    assert_eq!(got[0], ("x".to_string(), 8, site("Point", None, Some("x"))));
    assert_eq!(got[1], ("inner".to_string(), 18, site("Point", None, Some("y"))));
    assert_eq!(got.len(), 2);
}

#[test]
fn tuples_alternatives_and_at_bindings_bind_each_name() {
    let names: Vec<String> = bound("(a, [b, c]) | whole @ Some(d) | None | MAX")
        .into_iter()
        .map(|(n, _, _)| n)
        .collect();
    assert_eq!(names, ["a", "b", "c", "whole", "d"]);
}
