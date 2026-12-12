pub(super) fn parse_stats_args(args: &[String]) -> Result<Option<(u64, bool)>, String> {
    let mut seconds = 7 * 86_400;
    let mut json = false;
    let mut words = args.iter().map(String::as_str);
    while let Some(word) = words.next() {
        match word {
            "-h" | "--help" => return Ok(None),
            "-j" | "--json" => json = true,
            "--since" => {
                let value = words.next().unwrap_or_default();
                seconds = duration(value)
                    .ok_or_else(|| format!("invalid --since value '{value}': use <n>d or <n>h"))?;
            }
            _ => return Err(format!("unknown option '{word}'")),
        }
    }
    Ok(Some((seconds, json)))
}

fn duration(value: &str) -> Option<u64> {
    let (digits, unit) = match value.as_bytes().last()? {
        b'd' => (value.strip_suffix('d')?, 86_400),
        b'h' => (value.strip_suffix('h')?, 3_600),
        _ => return None,
    };
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u64>().ok()?.checked_mul(unit)
}
