//! Node util.inspect's default string rendering for the file/error properties of a warning context.

pub(super) fn inspect_config_string(text: &str) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    // Node's default maxStringLength is 10,000 UTF-16 units, even if that splits a surrogate pair.
    let shown = &units[..units.len().min(10_000)];
    let mut out = if shown.len() > 74 {
        // breakLength(80) minus property indentation(2) and quote/continuation allowance(4).
        shown
            .split_inclusive(|&unit| unit == 10)
            .map(quote)
            .collect::<Vec<_>>()
            .join(" +\n    ")
    } else {
        quote(shown)
    };
    if units.len() > shown.len() {
        let remaining = units.len() - shown.len();
        out.push_str(&format!(
            "... {remaining} more character{}",
            if remaining == 1 { "" } else { "s" }
        ));
    }
    out
}

fn quote(units: &[u16]) -> String {
    let delimiter = match (
        units.contains(&39),
        units.contains(&34),
        units.contains(&96) || units.windows(2).any(|pair| pair == [36, 123]),
    ) {
        (false, _, _) => '\'',
        (true, false, _) => '"',
        (true, true, false) => '`',
        _ => '\'',
    };
    let mut out = String::new();
    out.push(delimiter);
    for decoded in char::decode_utf16(units.iter().copied()) {
        match decoded {
            Ok(c) => out.push_str(&escape_char(c, delimiter)),
            Err(error) => out.push_str(&format!("\\u{:04x}", error.unpaired_surrogate())),
        }
    }
    out.push(delimiter);
    out
}

fn escape_char(c: char, delimiter: char) -> String {
    if c == '\\' || (c == '\'' && delimiter == '\'') {
        return format!("\\{c}");
    }
    if let Some((_, escaped)) = [('\u{08}', 'b'), ('\t', 't'), ('\n', 'n'), ('\u{0c}', 'f'), ('\r', 'r')]
        .iter()
        .find(|(raw, _)| *raw == c)
    {
        return format!("\\{escaped}");
    }
    if c < '\u{20}' || ('\u{7f}'..='\u{9f}').contains(&c) {
        return format!("\\x{:02X}", u32::from(c));
    }
    c.to_string()
}

pub(super) fn inspect_config_context(file: &str, error: Option<&str>) -> String {
    let mut properties = vec![format!("file: {}", inspect_config_string(file))];
    if let Some(error) = error {
        properties.push(format!("error: {}", inspect_config_string(error)));
    }
    // Node's compact=3 lookahead reserves entries*2 + opening-brace length + 10 at breakLength=80.
    if properties
        .iter()
        .map(|entry| entry.encode_utf16().count())
        .sum::<usize>()
        + properties.len() * 2
        + 11
        <= 80
        && !properties.iter().any(|entry| entry.contains('\n'))
    {
        format!("{{ {} }}", properties.join(", "))
    } else {
        format!("{{\n  {}\n}}", properties.join(",\n  "))
    }
}
