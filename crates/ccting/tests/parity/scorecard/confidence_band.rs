//! The band a returned entry's confidence score falls in.

/// `high` from 0.9; `mid` from 0.8 below 0.9 (0.8 is server spec rule 50's suspects line, strict below it);
/// `low` from 0.5 below 0.8; `weak` below 0.5; `none` when the answer showed no score.
pub fn confidence_band(confidence: Option<f64>) -> &'static str {
    match confidence {
        None => "none",
        Some(c) if c >= 0.9 => "high",
        Some(c) if c >= 0.8 => "mid",
        Some(c) if c >= 0.5 => "low",
        Some(_) => "weak",
    }
}
