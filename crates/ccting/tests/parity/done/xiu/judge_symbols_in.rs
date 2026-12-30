//! Done 11's A2 rows: every symbol in a file, with lines, plus the file's hash (SPEC-ting-xiu.md:16, :5).
use super::{case_json, check_hash, judged, XiuAnswers, XiuOwner, XiuVerdict};

/// The fixture's src/shapes.rs symbols the answer must hold at least, with their lines.
const SYMBOLS: [(&str, u64, u64); 4] = [("Circle", 2, 4), ("area", 7, 9), ("make_circle", 12, 14), ("draw", 16, 16)];

/// `A2-symbols` and `A2-hash` on `a2_file`. An answer that is not a JSON object fails both with the same answer.
pub fn judge_symbols_in(answers: &XiuAnswers) -> Vec<XiuVerdict> {
    let answer = case_json(answers, "a2_file");
    let symbols = answer.clone().and_then(|answer| {
        if answer["file"].as_str() != Some("src/shapes.rs") {
            return Err(format!("file is {}", answer["file"]));
        }
        let symbols = answer["symbols"].as_array().ok_or("no symbols array")?;
        let at = |&(name, start, end): &(&str, u64, u64)| {
            symbols.iter().any(|symbol| {
                symbol["name"].as_str() == Some(name)
                    && symbol["start_line"].as_u64() == Some(start)
                    && symbol["end_line"].as_u64() == Some(end)
            })
        };
        let missing: Vec<String> = SYMBOLS
            .iter()
            .filter(|symbol| !at(symbol))
            .map(|(name, start, end)| format!("{name} {start}-{end}"))
            .collect();
        if missing.is_empty() {
            Ok(format!("{} symbols; Circle 2-4, area 7-9, make_circle 12-14, draw 16-16", symbols.len()))
        } else {
            Err(format!("no {}", missing.join(", ")))
        }
    });
    let hash = answer.and_then(|answer| check_hash(answers, "a2_file", "src/shapes.rs", &answer));
    vec![
        judged("A2-symbols", ":16", XiuOwner::SymbolsIn, symbols),
        judged("A2-hash", ":5", XiuOwner::SymbolsIn, hash.map(|()| "the disk hash".into())),
    ]
}
