use crate::done::uncertainty::probability_claim;

/// Rule 51: the number "is not a probability"; denying it is fine, calling it one is not.
fn zut_probability_claim() {
    for (case, text, want) in [
        ("the spec's denial", "Confidence ranks how an edge was bound; it is not a probability.\n", None),
        ("a claim", "intro\nconfidence 0.7 is the probability the edge is right\n", Some(2)),
        ("a claim in another case", "Probabilities of each edge\n", Some(1)),
        ("an identifier is not the word", "- probabilityOf → score [name only]\n", None),
        ("quoted source in a fence is skipped", "```swift\n// the probability of rain\n```\nafter\n", None),
        ("the stderr part is skipped", "ok\n--- stderr ---\nprobability\n--- exit 0 ---\n", None),
        ("a denial and a claim on one line", "not a probability, but a probability band\n", Some(1)),
    ] {
        assert_eq!(probability_claim(text), want, "{case}");
    }
}

case_table! {
    zut_probability_claim,
}
