use super::LineageRun;

pub fn sparse_layout(run: &LineageRun) -> String {
    if run.fact("layout") == "plain" {
        return String::new();
    }
    let mut text = String::from(
        "\nSparse layout (how each level was made):\n\n\
         | level | git config | sparse-checkout patterns |\n|---|---|---|\n\
         | 1 | full checkout (the run's clone) | - |\n",
    );
    for n in 2..=run.fact("shape_levels").parse::<usize>().unwrap_or(0) {
        let config = match run.fact(&format!("sparse_config_level_{n}")) {
            "" => "not read",
            got => got,
        };
        let patterns: Vec<String> = run
            .fact(&format!("sparse_patterns_level_{n}"))
            .split_whitespace()
            .map(|pattern| format!("`{pattern}`"))
            .collect();
        let patterns = if patterns.is_empty() { "not read".into() } else { patterns.join(" ") };
        text.push_str(&format!("| {n} | {config} | {patterns} |\n"));
    }
    text
}
