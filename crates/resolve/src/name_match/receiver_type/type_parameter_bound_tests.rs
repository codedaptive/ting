// codechi:test rit
//! A type parameter of the declarations around a call.

use super::type_parameter_bound::type_parameter_bound;
use crate::test_support::swift_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;

const FILE: &str = "struct Runner<Engine: Motor> {
    func go<Fuel>(_ f: Fuel, _ e: Engine) {
        e.start()
    }
}
func free() {}
";

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_parameter_of_the_struct_or_method_around_the_call() {
    let ctx = swift_project(&[("Sources/A/R.swift", FILE)]);
    let r = uref(
        "c",
        "e.start",
        EdgeKind::Calls.into(),
        "Sources/A/R.swift",
        Language::Swift,
        3,
    );
    assert_eq!(
        type_parameter_bound("Engine", &r, &ctx),
        Some(Some("Motor".into()))
    );
    assert_eq!(type_parameter_bound("Fuel", &r, &ctx), Some(None));
    assert_eq!(type_parameter_bound("Motor", &r, &ctx), None);
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn nothing_around_a_line_outside_them() {
    let ctx = swift_project(&[("Sources/A/R.swift", FILE)]);
    let r = uref(
        "c",
        "e.start",
        EdgeKind::Calls.into(),
        "Sources/A/R.swift",
        Language::Swift,
        6,
    );
    assert_eq!(type_parameter_bound("Engine", &r, &ctx), None);
}
