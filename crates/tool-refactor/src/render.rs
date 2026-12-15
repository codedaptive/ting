use serde_json::Value;

fn location(site: &Value) -> String {
    let test = if site["test"] == true { " (test)" } else { "" };
    let column = site["column"].as_u64().map(|c| format!(":{c}")).unwrap_or_default();
    format!(
        "{} at {}:{}{column}{test}",
        site["item"].as_str().unwrap_or(""),
        site["file"].as_str().unwrap_or(""),
        site["line"]
    )
}

/// Render a rule 73 answer for a terminal.
pub fn render(v: Value) -> String {
    if let Some(msg) = v["unsupported"].as_str() {
        return msg.into();
    }
    let mut lines = vec![];
    for row in v["candidates"].as_array().into_iter().flatten() {
        let text = |key: &str| row[key].as_str().unwrap_or_default();
        let list = |v: &Value| {
            v.as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        };
        let evidence = &row["evidence"];
        lines.push(format!(
            "{}  {}  {}  {}",
            row["weight"],
            text("kind"),
            text("unit"),
            list(&row["items"])
        ));
        if let Some(chain) = evidence["chain"].as_array() {
            lines.push(format!(
                "  {}",
                chain.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" → ")
            ));
        }
        if let Some(class) = evidence["class"].as_str() {
            lines.push(format!("  {class} duplicate, {} tokens", evidence["tokens"]));
        }
        if let Some(users) = evidence.get("dependents") {
            lines.push(format!("  Used by {}", list(users)));
        }
        for (key, label) in [
            ("uses", "Uses"),
            ("wrappers", "Wrapped by"),
            ("callers", "Called by"),
            ("places", "Copy"),
        ] {
            for site in evidence[key].as_array().into_iter().flatten() {
                lines.push(format!("  {label} {}", location(site)));
            }
        }
        if let Some(site) = evidence["closing"].get("site") {
            lines.push(format!("  Closed by {}", location(site)));
        }
        if let Some(path) = evidence["closing"]["manifest"].as_str() {
            lines.push(format!("  Closed by {path}"));
        }
        for effect in evidence["effects"].as_array().into_iter().flatten() {
            lines.push(format!(
                "  {} at {}:{}",
                effect[2].as_str().unwrap_or(""),
                effect[0].as_str().unwrap_or(""),
                effect[1]
            ));
        }
        lines.push(format!("  {}", text("fix")));
    }
    if lines.is_empty() {
        lines.push("No refactor candidates found in the index.".into())
    }
    let details: Vec<_> = v["completeness"]["reasons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r["detail"].as_str())
        .collect();
    lines.push(if details.is_empty() {
        "Complete.".into()
    } else {
        format!("May be missing edges: {}", details.join("; "))
    });
    lines.join("\n")
}
