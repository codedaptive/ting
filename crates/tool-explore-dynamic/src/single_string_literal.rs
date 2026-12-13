//! One quoted key, with no second quoted literal and no mismatched closing quote.
use regex::Regex;
pub(super) fn single_string_literal(text: &str) -> Result<Option<String>, regex::Error> {
    let re = Regex::new(r#"^[^'"`]*(['"`])([A-Za-z0-9_.:-]{2,64})(['"`])[^'"`]*$"#)?;
    Ok(re.captures(text).and_then(|c| (c[1] == c[3]).then(|| c[2].to_string())))
}
