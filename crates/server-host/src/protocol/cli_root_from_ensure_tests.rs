// codechi:test zut
use super::cli_root::CliRoot;
use crate::builder::ProjectEnsureOutcome;

#[test]
fn zut_from_ensure_maps_each_outcome() {
    use CliRoot::{Building, Missing, OverCeiling, Ready};
    let building = ProjectEnsureOutcome::Building { root: "/built".into() };
    let ready = ProjectEnsureOutcome::Ready { root: "/built".into() };
    let over = ProjectEnsureOutcome::OverCeiling { root: "/built".into(), levels: 9 };
    let none = ProjectEnsureOutcome::None { unbuilt: None };
    for (case, outcome, fallback, expected) in [
        ("building/missing", building.clone(), Missing, Building("/built".into())),
        ("building/ready", building, Ready("/r".into()), Building("/built".into())),
        ("ready/missing", ready.clone(), Missing, Building("/built".into())),
        ("ready/ready", ready, Ready("/r".into()), Building("/built".into())),
        ("over/missing", over.clone(), Missing, OverCeiling("/built".into(), 9)),
        ("over/ready", over, Ready("/r".into()), OverCeiling("/built".into(), 9)),
        ("none/missing", none.clone(), Missing, Missing),
        ("none/ready", none, Ready("/r".into()), Ready("/r".into())),
    ] {
        let actual = CliRoot::from_ensure(outcome, fallback);
        assert!(match expected {
            Building(path) => matches!(actual, Building(root) if root == path),
            Ready(path) => matches!(actual, Ready(root) if root == path),
            OverCeiling(path, n) => matches!(actual, OverCeiling(root, levels) if root == path && levels == n),
            Missing => matches!(actual, Missing),
        }, "{case}");
    }
}
