// codechi:test zut
use super::same_shape::same_shape;
use ::repo_state::{RequiredChain, RequiredStep, Revision};

fn chain(head: &str, branch: &str, steps: &[(&str, &str)]) -> RequiredChain {
    RequiredChain::Layers {
        head: Revision(head.into()),
        branch: Some(branch.into()),
        steps: steps
            .iter()
            .map(|(branch, commit)| RequiredStep { branch: Some((*branch).into()), commit: Revision((*commit).into()) })
            .collect(),
    }
}

#[test]
fn same_shape_holds_while_the_branch_and_the_step_branches_hold() {
    let recorded = chain("h1", "request", &[("main", "m1"), ("zone", "z1")]);
    for (name, now, want) in [
        ("a new head", chain("h2", "request", &[("main", "m1"), ("zone", "z1")]), true),
        ("a moved step", chain("h2", "request", &[("main", "m1"), ("zone", "z2")]), true),
        ("another branch at the same steps", chain("h1", "other", &[("main", "m1"), ("zone", "z1")]), false),
        ("another parent branch", chain("h1", "request", &[("main", "m1"), ("zone2", "z1")]), false),
        ("a step taken away", chain("h1", "request", &[("main", "m1")]), false),
        ("no layers", RequiredChain::OwnLayer, false),
    ] {
        assert_eq!(same_shape(&recorded, &now), want, "{name}");
    }
}
