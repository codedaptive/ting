// codechi:test rit
//! A navigation command's guidance after it read the index (SPEC-ting-server rule 53): text is
//! the line, one blank line and the end lines; `--json` is one object of `message` and the state
//! members, the message never carrying a colour escape.

use super::guidance_answer;
use ::cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS as G};
use serde_json::{json, Map, Value};

/// The guidance line as the commands build it: the info glyph painted blue, then the words.
fn line(glyphs: &Glyphs) -> Result<String, String> {
    let c = &glyphs.colors;
    Ok(format!("{} Symbol \"zzzq\" not found\n", c.paint(c.blue, glyphs.info)))
}

fn members(stale: bool) -> Map<String, Value> {
    let mut members = Map::new();
    let layer = json!({"folder": "/repo", "revision": "abc", "writes": 3});
    members.insert("indexState".into(), json!([layer]));
    if stale {
        members.insert("staleFiles".into(), json!(["a.ts"]));
    }
    members
}

#[test]
fn zut_guidance_answer() {
    let ansi = Glyphs { colors: ANSI_COLORS, ..G };
    let painted = format!("{}{}{}", ANSI_COLORS.blue, G.info, ANSI_COLORS.reset);
    let message = format!("{} Symbol \\\"zzzq\\\" not found", G.info);
    let rows = [
        (
            "text",
            G,
            false,
            false,
            format!("{} Symbol \"zzzq\" not found\n\nIndex: abc write 3\n", G.info),
        ),
        (
            "text, a stale file",
            G,
            false,
            true,
            format!("{} Symbol \"zzzq\" not found\n\nStale: a.ts\nIndex: abc write 3\n", G.info),
        ),
        (
            "text keeps the colour",
            ansi,
            false,
            false,
            format!("{painted} Symbol \"zzzq\" not found\n\nIndex: abc write 3\n"),
        ),
        (
            "json",
            G,
            true,
            false,
            format!(
                "{{\n  \"message\": \"{message}\",\n  \"indexState\": [\n    {{\n      \"folder\": \
                 \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 3\n    }}\n  ]\n}}\n"
            ),
        ),
        (
            "json, colour on: a plain message",
            ansi,
            true,
            true,
            format!(
                "{{\n  \"message\": \"{message}\",\n  \"indexState\": [\n    {{\n      \"folder\": \
                 \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 3\n    }}\n  ],\n  \
                 \"staleFiles\": [\n    \"a.ts\"\n  ]\n}}\n"
            ),
        ),
    ];
    for (case, glyphs, json, stale, expected) in rows {
        let mut out = Vec::new();
        assert_eq!(guidance_answer(line, &glyphs, members(stale), json, &mut out), Ok(0), "{case}");
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{case}");
    }
    let failed = |_: &Glyphs| Err("search failed".to_string());
    let answered = guidance_answer(failed, &G, members(false), true, &mut Vec::new());
    assert_eq!(answered, Err("search failed".to_string()));
}
