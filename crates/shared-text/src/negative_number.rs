/// Commander's negative-number operand, `-\d*\.?\d+(e[+-]?\d+)?`: no declaration here looks like one, so such a
/// token is a positional.
pub fn negative_number(arg: &str) -> bool {
    let Some(number) = arg.strip_prefix('-') else {
        return false;
    };
    let (mantissa, exponent) = number.split_once('e').map_or((number, None), |(m, e)| (m, Some(e)));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or(("", mantissa));
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
    whole.bytes().all(|byte| byte.is_ascii_digit()) && digits(fraction) && exponent_ok
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
