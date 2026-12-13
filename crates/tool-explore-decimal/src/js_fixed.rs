//! JavaScript toFixed for explore's decimal precisions, using the exact binary64 value.
use crate::FixedPrecision;

pub fn js_fixed(value: f64, precision: FixedPrecision) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    if value.is_infinite() {
        return if value < 0.0 { "-Infinity" } else { "Infinity" }.into();
    }
    if value.abs() >= 1e21 {
        let scientific = format!("{value:e}");
        return scientific
            .split_once('e')
            .map_or(scientific.clone(), |(n, e)| format!("{n}e{}{e}", if e.starts_with('-') { "" } else { "+" }));
    }
    let digits: u32 = match precision {
        FixedPrecision::One => 1,
        FixedPrecision::Two => 2,
        FixedPrecision::Five => 5,
    };
    let bits = value.abs().to_bits();
    let biased = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1u64 << 52) - 1);
    let (mantissa, exponent) =
        if biased == 0 { (fraction, -1074) } else { (fraction | (1u64 << 52), biased - 1023 - 52) };
    // Scaling the exact rational by 10^digits is multiplication by 5^digits and a power of two.
    // Rounding value*10^digits as an f64 first would turn values such as 2.55 into false decimal ties.
    let numerator = u128::from(mantissa) * 5u128.pow(digits);
    let shift = exponent + digits as i32;
    let rounded = if shift >= 0 {
        // abs(value)<1e21 and at most five decimals put the scaled result below 1e26, well within u128.
        numerator << shift as u32
    } else {
        let divisor_shift = (-shift) as u32;
        if divisor_shift >= 128 {
            0
        } else {
            let integral = numerator >> divisor_shift;
            let remainder = numerator & ((1u128 << divisor_shift) - 1);
            integral + u128::from(remainder >= (1u128 << (divisor_shift - 1)))
        }
    };
    let scale = 10u128.pow(digits);
    format!(
        "{}{}.{:0width$}",
        if value < 0.0 { "-" } else { "" },
        rounded / scale,
        rounded % scale,
        width = digits as usize
    )
}
