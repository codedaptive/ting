use crate::regexp_group::RegexpGroup;
use crate::regexp_parser::RegexpParser;
use crate::regexp_scan_captures::regexp_scan_captures;

/// Port of grep-core.ts's `new RegExp(pattern, ignoreCase ? 'i' : '')` check.
/// The non-Unicode (Annex B) parser follows V8's `src/regexp/regexp-parser.cc`;
/// `js_pattern_error_cases.jsonl` checks its errors against a Node v26.12.0 corpus.
pub fn js_pattern_error(pattern: &str, ignore_case: bool) -> Option<String> {
    let input: Vec<u16> = pattern.encode_utf16().collect();
    let (total_captures, has_names) = regexp_scan_captures(&input);
    RegexpParser {
        input,
        position: 0,
        captures: 0,
        total_captures,
        has_names,
        groups: vec![RegexpGroup::default()],
        names: Default::default(),
        references: Vec::new(),
    }
    .parse()
    .err()
    .map(|reason| {
        format!("Invalid regular expression: /{pattern}/{}: {reason}", if ignore_case { "i" } else { "" })
    })
}
