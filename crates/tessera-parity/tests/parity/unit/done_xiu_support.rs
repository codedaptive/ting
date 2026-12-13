//! Hand-made ANSWERS for the Done 11 unit tests: the fixture's src/shapes.rs and MCP results around a text.
use crate::done::xiu::{XiuAnswers, XiuOutcome, XiuVerdict};

/// Each verdict as (id, outcome), the part most rows assert.
pub fn outcomes(verdicts: &[XiuVerdict]) -> Vec<(&str, XiuOutcome)> {
    verdicts.iter().map(|verdict| (verdict.id.as_str(), verdict.outcome)).collect()
}

/// The fixture's src/shapes.rs; its first line holds `é` (2 bytes) and `✓` (3 bytes), so every later byte offset is
/// 3 more than its char offset.
pub const SHAPES: &str = "// Shapes for the Done 11 check: café ✓ (multi-byte, so byte and char offsets differ).
pub struct Circle {
    pub radius: f64,
}

impl Circle {
    pub fn area(&self) -> f64 {
        3.0 * self.radius * self.radius
    }
}

pub fn make_circle() -> Circle {
    Circle { radius: 1.0 }
}

pub fn draw() {}
";

/// `botlink call`'s stdout for a result whose text is `text`.
pub fn mcp(text: &str) -> String {
    serde_json::json!({"content": [{"type": "text", "text": text}]}).to_string()
}

/// Answers holding `facts`, each call's text wrapped as an MCP result, and `bytes` by (case, path).
pub fn answers(facts: &[(&str, &str)], calls: &[(&str, &str)], bytes: &[(&str, &str, &str)]) -> XiuAnswers {
    XiuAnswers {
        facts: facts.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        calls: calls.iter().map(|(case, text)| (case.to_string(), mcp(text))).collect(),
        bytes: bytes.iter().map(|(case, path, b)| ((case.to_string(), path.to_string()), b.as_bytes().to_vec())).collect(),
        ..XiuAnswers::default()
    }
}
