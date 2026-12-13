//! Integer display for diagnostic tables, with the fork's en-US grouping.
pub(super) fn diagnostic_number(n: f64) -> String {
    let text = format!("{:.0}", n.round());
    let (sign, digits) = text.strip_prefix('-').map_or(("", text.as_str()), |s| ("-", s));
    let mut out = String::from(sign);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}
