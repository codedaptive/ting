pub(crate) fn mode_verdict(layout: &str, shapes: &[(&str, &str)], run_verdicts: &[&str]) -> String {
    if let Some(worst) = ["FAIL", "NOT READY"].into_iter().find(|v| run_verdicts.contains(v)) {
        return worst.into();
    }
    if shapes.is_empty() {
        return format!("INCOMPLETE: no {layout} run");
    }
    let missing = if layout == "given" { Vec::new() } else { missing_shapes(layout, shapes) };
    if !missing.is_empty() {
        return format!("INCOMPLETE: not run in this run: {}", missing.join(", "));
    }
    if run_verdicts.contains(&"NOT RUN") {
        return "NOT RUN".into();
    }
    "PASS".into()
}

fn missing_shapes(layout: &str, shapes: &[(&str, &str)]) -> Vec<String> {
    let mut corpora: Vec<&str> = Vec::new();
    if shapes.iter().any(|&(corpus, _)| corpus != "moot" && corpus != "ting") {
        corpora.extend(["moot", "ting"]);
    }
    for &(corpus, _) in shapes {
        if !corpora.contains(&corpus) {
            corpora.push(corpus);
        }
    }
    corpora
        .into_iter()
        .flat_map(|corpus| ["4", "8", "9"].map(|n| (corpus, format!("{layout}-{n}"))))
        .filter(|(corpus, shape)| !shapes.iter().any(|&(c, s)| c == *corpus && s == shape.as_str()))
        .map(|(corpus, shape)| format!("{corpus}-{shape}"))
        .collect()
}
