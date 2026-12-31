// codechi:test zut
use crate::done::lineage::{sparse_layout, LineageRun};

#[test]
fn zut_sparse_layout() {
    for (case, facts, expected) in [
        ("plain", vec![("layout", "plain"), ("shape_levels", "4")], ""),
        ("sparse four", vec![
            ("layout", "sparse"), ("shape_levels", "4"),
            ("sparse_config_level_2", "core.sparseCheckout=true core.sparseCheckoutCone=true"),
            ("sparse_patterns_level_2", "/* !/*/ /parity-lineage/"),
            ("sparse_config_level_3", "core.sparseCheckout=true core.sparseCheckoutCone=true"),
            ("sparse_patterns_level_3", "/* !/*/ /apps/mootx01/ /parity-lineage/"),
            ("sparse_config_level_4", "core.sparseCheckout=true core.sparseCheckoutCone=true"),
            ("sparse_patterns_level_4", "/* !/*/ /parity-lineage/"),
        ], "\nSparse layout (how each level was made):\n\n| level | git config | sparse-checkout patterns |\n|---|---|---|\n| 1 | full checkout (the run's clone) | - |\n| 2 | core.sparseCheckout=true core.sparseCheckoutCone=true | `/*` `!/*/` `/parity-lineage/` |\n| 3 | core.sparseCheckout=true core.sparseCheckoutCone=true | `/*` `!/*/` `/apps/mootx01/` `/parity-lineage/` |\n| 4 | core.sparseCheckout=true core.sparseCheckoutCone=true | `/*` `!/*/` `/parity-lineage/` |\n"),
        ("missing facts", vec![("layout", "sparse"), ("shape_levels", "2")], "\nSparse layout (how each level was made):\n\n| level | git config | sparse-checkout patterns |\n|---|---|---|\n| 1 | full checkout (the run's clone) | - |\n| 2 | not read | not read |\n"),
        ("sparse level 1 from facts", vec![
            ("layout", "sparse"), ("shape_levels", "2"),
            ("sparse_config_level_1", "core.sparseCheckout=true core.sparseCheckoutCone=true"),
            ("sparse_patterns_level_1", "/* !/*/ /docs/"),
        ], "\nSparse layout (how each level was made):\n\n| level | git config | sparse-checkout patterns |\n|---|---|---|\n| 1 | core.sparseCheckout=true core.sparseCheckoutCone=true | `/*` `!/*/` `/docs/` |\n| 2 | not read | not read |\n"),
        ("given", vec![
            ("layout", "given"), ("shape_levels", "3"),
            ("sparse_config_level_1", "core.sparseCheckout=true core.sparseCheckoutCone=true"),
            ("sparse_patterns_level_1", "/* !/*/ /docs/"),
            ("inheritance_level_1", "trunk: own layer only; holds a.rs docs/b.md"),
            ("sparse_config_level_2", "core.sparseCheckout=true core.sparseCheckoutCone=true"),
            ("sparse_patterns_level_2", "/* !/*/ /src/"),
            ("inheritance_level_2", "own commits: src/c.rs; from the parent layer alone: a.rs docs/b.md"),
        ], "\nSparse layout (how each level was made):\n\n| level | git config | sparse-checkout patterns | inheritance |\n|---|---|---|---|\n| 1 | core.sparseCheckout=true core.sparseCheckoutCone=true | `/*` `!/*/` `/docs/` | trunk: own layer only; holds a.rs docs/b.md |\n| 2 | core.sparseCheckout=true core.sparseCheckoutCone=true | `/*` `!/*/` `/src/` | own commits: src/c.rs; from the parent layer alone: a.rs docs/b.md |\n| 3 | not read | not read | not read |\n"),
    ] {
        let run = LineageRun {
            name: "r".into(), facts: facts.into_iter().map(|(k, v)| (k.into(), v.into())).collect(),
            steps: vec![], guidance: vec![], ninth: vec![], parent_moves: vec![],
        };
        assert_eq!(sparse_layout(&run), expected, "{case}");
    }
}
