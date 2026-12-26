pub fn storage_expected_steps(layout: &str, shape_levels: usize) -> Vec<String> {
    let given = layout == "given";
    let mut labels = vec!["first-checkout".into()];
    labels.extend((2..=shape_levels).map(|n| format!("checkout-{n}")));
    if shape_levels <= 8 {
        labels.extend((1..shape_levels + usize::from(given)).map(|n| format!("compare-level-{n}")));
        labels.push("expected-view".into());
    }
    if given {
        return labels;
    }
    if shape_levels <= 8 {
        labels.push("edit".into());
    }
    labels.push("pre-removed".into());
    labels.push("removed".into());
    labels
}
