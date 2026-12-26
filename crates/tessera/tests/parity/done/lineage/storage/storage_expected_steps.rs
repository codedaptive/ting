pub fn storage_expected_steps(shape_levels: usize) -> Vec<String> {
    let mut labels = vec!["first-checkout".into()];
    labels.extend((2..=shape_levels).map(|n| format!("checkout-{n}")));
    if shape_levels <= 8 {
        labels.extend((1..shape_levels).map(|n| format!("compare-level-{n}")));
        labels.push("expected-view".into());
        labels.push("edit".into());
    }
    labels.push("pre-removed".into());
    labels.push("removed".into());
    labels
}
