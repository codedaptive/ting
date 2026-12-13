//! `js_number_value`: an `f64` as a JSON value that prints the way JavaScript prints the number.

use serde_json::Value;

/// JavaScript's largest exactly representable integer plus one (`Number.MAX_SAFE_INTEGER + 1`): below it an
/// integral `f64` converts to `i64` without loss.
const SAFE_INTEGER_LIMIT: f64 = 9_007_199_254_740_992.0;

/// `x` as a JSON value whose text is JavaScript's for the values the renderers are given: resolver confidences, which
/// lie in 0..=1 with few decimals. An integral value below 2^53 prints without a fraction (`1`, not serde's `1.0`);
/// any other finite value prints in serde's shortest round-trip form (`0.4`), which matches JavaScript except for
/// 1e-6 <= |x| < 1e-5 (serde `1e-6`, JavaScript `0.000001`) and integral values at or above 2^53 (serde
/// `9007199254740992.0`, JavaScript `9007199254740992`). A non-finite value is `null`, as `JSON.stringify` gives it;
/// a JavaScript template string would print `NaN` or `Infinity` instead.
pub(super) fn js_number_value(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < SAFE_INTEGER_LIMIT {
        // Exact: the value is integral and inside i64's range. `-0.0` becomes `0`, as JavaScript prints it.
        Value::from(x as i64)
    } else {
        Value::from(x)
    }
}
