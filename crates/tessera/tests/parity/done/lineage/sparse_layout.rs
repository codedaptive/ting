use super::LineageRun;

pub fn sparse_layout(run: &LineageRun) -> String {
    let layout = run.fact("layout");
    if layout == "plain" {
        return String::new();
    }
    let given = layout == "given";
    let (head, rule) = if given { (" inheritance |", "---|") } else { ("", "") };
    let mut text = format!(
        "\nSparse layout (how each level was made):\n\n\
         | level | git config | sparse-checkout patterns |{head}\n|---|---|---|{rule}\n"
    );
    for n in 1..=run.fact("shape_levels").parse::<usize>().unwrap_or(0).max(1) {
        let (config, patterns) = if n == 1 && run.fact("sparse_config_level_1").is_empty() {
            ("full checkout (the run's clone)".into(), "-".into())
        } else {
            (fact_cell(run, &format!("sparse_config_level_{n}")), patterns_cell(run, n))
        };
        text.push_str(&format!("| {n} | {config} | {patterns} |"));
        if given {
            text.push_str(&format!(" {} |", fact_cell(run, &format!("inheritance_level_{n}"))));
        }
        text.push('\n');
    }
    text
}

fn fact_cell(run: &LineageRun, key: &str) -> String {
    match run.fact(key) {
        "" => "not read".into(),
        got => got.replace('|', "\\|"),
    }
}

fn patterns_cell(run: &LineageRun, n: usize) -> String {
    let patterns: Vec<String> = run
        .fact(&format!("sparse_patterns_level_{n}"))
        .split_whitespace()
        .map(|pattern| format!("`{pattern}`"))
        .collect();
    if patterns.is_empty() {
        return "not read".into();
    }
    patterns.join(" ")
}
