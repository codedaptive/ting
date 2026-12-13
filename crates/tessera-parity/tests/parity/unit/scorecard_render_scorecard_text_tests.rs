use crate::scorecard::{render_scorecard_text, SideTotals};

// The scorecard at abc123 for sides with no tallies: empty tables, the prose, and no miss list.
const EMPTY_CARD: &str = "## Correct answers at abc123\n\n\
    | Kind | Answer | Tessera recall | Tessera precision | Tessera line differs \
    | Fork recall | Fork precision | Fork line differs |\n\
    |---|---|---|---|---|---|---|---|\n\n\
    | Band | Name only | Tessera right | Tessera wrong | Fork right | Fork wrong |\n\
    |---|---|---|---|---|---|\n\n\
    The confidence score is a ranking of how an edge was bound, not a probability \
    (server spec rule 51).\n\
    Recall per band is not counted: a missed edge has no band.\n\
    Expected completeness reasons named: Tessera 0/0, fork 0/0.\n";

fn zut_render_scorecard_text() {
    for (case, run, tessera_misses, fork_misses, prefix, suffix) in [
        (
            "empty groups",
            "Run: empty",
            vec![],
            vec![],
            "# Scorecards\n\nRun: empty\n\n",
            "\n### Tessera misses against the fork's\n\n\
             #### Tessera wrong where the fork is right (0)\nNone.\n\n\
             #### Both wrong: reason not named (0)\nNone.\n\n\
             #### Both wrong: edges (0)\nNone.\n\n\
             #### Fork wrong where Tessera is right (0)\nNone.\n\n",
        ),
        (
            "all groups, byte ordering and duplicates, each Tessera miss once",
            "Run: selected versions",
            vec![
                "z only",
                "shared z edge",
                "shared z reason not named",
                "A only",
                "shared A edge",
                "shared A reason not named",
                "z only",
                "shared z edge",
                "shared z reason not named",
            ],
            vec![
                "z fork",
                "shared z reason not named",
                "shared A edge",
                "A fork",
                "shared z edge",
                "shared A reason not named",
                "z fork",
                "shared A edge",
                "shared A reason not named",
            ],
            "# Scorecards\n\nRun: selected versions\n\n",
            "\n### Tessera misses against the fork's\n\n\
             #### Tessera wrong where the fork is right (2)\n- A only\n- z only\n\n\
             #### Both wrong: reason not named (2)\n\
             - shared A reason not named\n- shared z reason not named\n\n\
             #### Both wrong: edges (2)\n- shared A edge\n- shared z edge\n\n\
             #### Fork wrong where Tessera is right (2)\n- A fork\n- z fork\n\n",
        ),
    ] {
        let tessera = SideTotals {
            misses: tessera_misses.into_iter().map(str::to_owned).collect(),
            ..SideTotals::default()
        };
        let fork = SideTotals {
            misses: fork_misses.into_iter().map(str::to_owned).collect(),
            ..SideTotals::default()
        };
        let expected = format!("{prefix}{EMPTY_CARD}{suffix}");
        assert_eq!(
            render_scorecard_text(run, "abc123", &tessera, &fork),
            expected,
            "{case}"
        );
    }
}

case_table! {
    zut_render_scorecard_text,
}
